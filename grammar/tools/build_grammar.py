#!/usr/bin/env python3
"""Build the Zamani ANTLR grammar.

ANTLR resolves ``import X;`` by looking for a file named ``X.g4`` in a single
library directory. The Zamani grammar is organised by domain in nested
folders with lower-case file names, so this tool stages every grammar that the
root grammar reaches into one flat directory, named by its declared grammar
name, and runs the ANTLR tool on the root grammar there.

The tool fails when:

* two files declare the same grammar name;
* an imported grammar is not declared by any file;
* a reachable grammar file has no grammar declaration;
* ANTLR reports any error.

Usage::

    python3 grammar/tools/build_grammar.py --antlr-jar antlr-4.13.2-complete.jar

The jar may also be given in the ``ANTLR4_JAR`` environment variable.
Only the Python standard library and a Java runtime are required.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

GRAMMAR_DIR = Path(__file__).resolve().parent.parent
REPO_ROOT = GRAMMAR_DIR.parent
DEFAULT_ROOT = "Zamani"
DEFAULT_OUT = REPO_ROOT / "target" / "grammar"

_DECL = re.compile(r"^\s*(?:(lexer|parser)\s+)?grammar\s+([A-Za-z_]\w*)\s*;", re.M)
_IMPORT = re.compile(r"^\s*import\s+([^;]*);", re.M)
_ERROR = re.compile(r"^error\((\d+)\):", re.M)
_WARNING = re.compile(r"^warning\((\d+)\):", re.M)


def strip_comments(text: str) -> str:
    """Remove comments while keeping string literals and line numbers."""
    out: list[str] = []
    i, n = 0, len(text)
    while i < n:
        if text.startswith("/*", i):
            end = text.find("*/", i + 2)
            end = n if end < 0 else end + 2
            out.append("\n" * text.count("\n", i, end))
            i = end
        elif text.startswith("//", i):
            end = text.find("\n", i)
            i = n if end < 0 else end
        elif text[i] == "'":
            j = i + 1
            while j < n and text[j] not in "'\n":
                j += 2 if text[j] == "\\" else 1
            out.append(text[i : j + 1])
            i = j + 1
        else:
            out.append(text[i])
            i += 1
    return "".join(out)


@dataclass
class GrammarFile:
    path: Path
    kind: str | None
    name: str | None
    imports: list[str] = field(default_factory=list)


def scan(grammar_dir: Path) -> list[GrammarFile]:
    files: list[GrammarFile] = []
    for path in sorted(grammar_dir.rglob("*.g4")):
        relative = path.relative_to(grammar_dir)
        if "tools" in relative.parts:
            continue
        if any(not part.strip() or "\n" in part or part != part.strip() for part in relative.parts):
            # Paths with line breaks or surrounding spaces are malformed
            # repository entries, not grammar sources.
            print(f"note: skipping malformed path {str(relative)[:60]!r}...")
            continue
        text = strip_comments(path.read_text(encoding="utf-8", errors="replace"))
        decl = _DECL.search(text)
        imports: list[str] = []
        for match in _IMPORT.finditer(text):
            for item in match.group(1).split(","):
                item = item.strip()
                if item:
                    imports.append(item.split("=")[-1].strip())
        files.append(
            GrammarFile(
                path=path,
                kind=(decl.group(1) or "combined") if decl else None,
                name=decl.group(2) if decl else None,
                imports=imports,
            )
        )
    return files


def resolve(files: list[GrammarFile], root: str) -> tuple[list[GrammarFile], list[str]]:
    problems: list[str] = []
    by_name: dict[str, list[GrammarFile]] = {}
    for grammar in files:
        if grammar.name:
            by_name.setdefault(grammar.name, []).append(grammar)

    for name, owners in sorted(by_name.items()):
        if len(owners) > 1:
            paths = ", ".join(str(g.path.relative_to(GRAMMAR_DIR)) for g in owners)
            problems.append(f"grammar {name} is declared by more than one file: {paths}")

    reachable: list[GrammarFile] = []
    seen: set[str] = set()
    pending = [(root, "<root>")]
    while pending:
        name, importer = pending.pop()
        if name in seen:
            continue
        seen.add(name)
        owners = by_name.get(name)
        if not owners:
            problems.append(f"grammar {name} (imported by {importer}) is not declared by any file")
            continue
        grammar = owners[0]
        reachable.append(grammar)
        for imported in reversed(grammar.imports):
            pending.append((imported, name))
    return reachable, problems


_RULE_START = re.compile(r"^[ \t]*(?:fragment[ \t]+)?([A-Za-z_]\w*)[ \t\n]*(?:\[[^\]]*\][ \t\n]*)?:", re.M)


def rule_bodies(text: str) -> dict[str, tuple[int, str]]:
    """Map each rule name to (line, body with whitespace collapsed)."""
    text = strip_comments(text)
    rules: dict[str, tuple[int, str]] = {}
    pos = 0
    while True:
        match = _RULE_START.search(text, pos)
        if not match:
            return rules
        i, depth = match.end(), 0
        while i < len(text):
            ch = text[i]
            if ch == "'":
                j = i + 1
                while j < len(text) and text[j] != "'":
                    j += 2 if text[j] == "\\" else 1
                i = j + 1
                continue
            if ch in "({":
                depth += 1
            elif ch in ")}":
                depth -= 1
            elif ch == ";" and depth <= 0:
                break
            i += 1
        name = match.group(1)
        if name not in ("grammar", "import", "options", "tokens", "channels", "mode"):
            line = text.count("\n", 0, match.start()) + 1
            rules.setdefault(name, (line, " ".join(text[match.end():i].split())))
        pos = i + 1


def hidden_rules(reachable: list[GrammarFile]) -> list[tuple[str, str, list[str]]]:
    """Rules that an earlier grammar in import order hides with a different body.

    ANTLR keeps the first definition of a rule it meets while merging imported
    grammars (depth-first, in import order) and silently drops the rest, so a
    differing later definition is syntax the generated parser does not accept.
    """
    first: dict[str, tuple[str, str]] = {}
    hidden: dict[str, list[str]] = {}
    for grammar in reachable:
        rel = str(grammar.path.relative_to(GRAMMAR_DIR))
        for name, (line, body) in rule_bodies(grammar.path.read_text(encoding="utf-8", errors="replace")).items():
            if name not in first:
                first[name] = (f"{rel}:{line}", body)
            elif body != first[name][1]:
                hidden.setdefault(name, []).append(f"{rel}:{line}")
    return [(name, first[name][0], places) for name, places in sorted(hidden.items())]


def stage(reachable: list[GrammarFile], staging: Path) -> None:
    if staging.exists():
        shutil.rmtree(staging)
    staging.mkdir(parents=True)
    for grammar in reachable:
        shutil.copyfile(grammar.path, staging / f"{grammar.name}.g4")


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--antlr-jar", default=os.environ.get("ANTLR4_JAR"))
    parser.add_argument("--root", default=DEFAULT_ROOT, help="root grammar name")
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--language", default="Java", help="ANTLR target language")
    parser.add_argument("--java", default=os.environ.get("JAVA", "java"))
    parser.add_argument(
        "--antlr-arg",
        action="append",
        default=[],
        help="extra argument for the ANTLR tool, for example -no-listener",
    )
    parser.add_argument(
        "--list", action="store_true", help="print the staged grammars and stop"
    )
    parser.add_argument(
        "--hidden-rules",
        action="store_true",
        help="print rules whose later, different definitions ANTLR drops, and stop",
    )
    args = parser.parse_args(argv)

    files = scan(GRAMMAR_DIR)
    reachable, problems = resolve(files, args.root)

    for grammar in files:
        if grammar.name is None and grammar.path.stat().st_size:
            rel = grammar.path.relative_to(GRAMMAR_DIR)
            print(f"note: {rel} has no grammar declaration and is not built")

    if problems:
        for problem in problems:
            print(f"error: {problem}")
        print(f"{len(problems)} grammar layout problem(s); nothing was generated")
        return 1

    staging = args.out / "staging"
    generated = args.out / "generated" / args.language.lower()
    stage(reachable, staging)
    if args.hidden_rules:
        found = hidden_rules(reachable)
        for name, used, places in found:
            print(f"{name}\tused: {used}\thidden: {', '.join(places)}")
        print(f"{len(found)} rule(s) have a hidden definition that differs from the one used")
        return 0
    if args.list:
        for grammar in reachable:
            print(f"{grammar.name}\t{grammar.kind}\t{grammar.path.relative_to(GRAMMAR_DIR)}")
        return 0

    if not args.antlr_jar:
        print("error: give --antlr-jar or set ANTLR4_JAR to the ANTLR 4 complete jar")
        return 2

    if generated.exists():
        shutil.rmtree(generated)
    generated.mkdir(parents=True)
    command = [
        args.java,
        "-jar",
        str(Path(args.antlr_jar).resolve()),
        "-Dlanguage=" + args.language,
        "-o",
        str(generated),
        "-Xexact-output-dir",
        *args.antlr_arg,
        "-lib",
        str(staging),
        f"{args.root}.g4",
    ]
    result = subprocess.run(command, cwd=staging, capture_output=True, text=True)
    output = "\n".join(
        line
        for line in (result.stdout + result.stderr).splitlines()
        if not line.startswith("Picked up JAVA_TOOL_OPTIONS")
    )
    if output:
        print(output)
    errors = len(_ERROR.findall(output))
    warnings = len(_WARNING.findall(output))
    print(
        f"{len(reachable)} grammars staged; ANTLR reported {errors} error(s) "
        f"and {warnings} warning(s)"
    )
    if result.returncode != 0 or errors:
        return 1
    print(f"generated parser: {generated}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
