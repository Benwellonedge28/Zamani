# Grammar tools

## build_grammar.py

Builds the Zamani ANTLR grammar rooted at `grammar/Zamani.g4`.

ANTLR resolves `import X;` by looking for `X.g4` in one directory, while the
Zamani grammar is organised by domain in nested folders with lower-case file
names. The tool stages every grammar reachable from the root into
`target/grammar/staging/`, one file per declared grammar name, and runs ANTLR
there. Generated code goes to `target/grammar/generated/<language>/`.

```sh
curl -sSfL -o antlr.jar https://repo1.maven.org/maven2/org/antlr/antlr4/4.13.2/antlr4-4.13.2-complete.jar
python3 grammar/tools/build_grammar.py --antlr-jar antlr.jar --antlr-arg=-no-listener
```

Options:

- `--language Python3` (or any ANTLR target) changes the generated language.
- `--antlr-arg=...` passes an argument to ANTLR; repeat it for more.
- `--list` prints the staged grammars with their source files.

The tool fails on any layout problem (a grammar name declared twice, an
import no file declares, a reachable file with no grammar declaration) and on
any ANTLR error. It needs only Python 3 and Java.

The recognizers generated from the combined root are named `ZamaniLexer` and
`ZamaniParser`. For that reason the imported boundary grammars in
`grammar/antlr/` are declared as `ZamaniLexerGrammar` and
`ZamaniParserGrammar`.

To try the grammar on a file without compiling anything, use the ANTLR
interpreter from the staging folder:

```sh
cd target/grammar/staging
java -Xss64m -Xmx6g -cp ../../../antlr.jar org.antlr.v4.gui.Interpreter Zamani.g4 program -tree path/to/file.zm
```

## Current state

- ANTLR generates the lexer and parser with no errors.
- Every token name that parser rules use has a lexer rule, apart from five
  placeholders in `core/compilation-unit.g4` (`CONSTRAINT_DECLARATION`,
  `PREFERENCE_DECLARATION`, `EXTERN_DECLARATION`, `LANGUAGE_DECLARATION`,
  `TEMPORAL_STATEMENT`) whose constructs no grammar defines yet.
- Keywords that parser rules used but no lexer defined are in
  `lexer/contextual-keywords.g4`. `identifier` accepts all of them
  (`core/contextual-keywords.g4`), so they still work as names.
- `antlr/ZamaniParserBridges.g4` connects references that had no owning rule
  to the rule that owns the construct. Each bridge should go once the
  referencing grammar uses the owning rule directly.
- Variable declarations, function declarations and function bodies with
  `let`, arithmetic and `return` parse without errors. `import a::b;`,
  struct literals (`Point { x: 1.0 }`) and `if` without parentheses do not
  parse yet.
- The ANTLR interpreter needs several minutes for a small function, so it is
  for spot checks only. The Java target cannot be compiled at this size (the
  class-file constant pool and method size limits are exceeded).
