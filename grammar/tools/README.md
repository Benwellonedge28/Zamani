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
- About 1,000 token names that parser rules use are not defined by any lexer
  rule (ANTLR warning 125), for example `SEMI` where the lexer defines
  `SEMICOLON`. Alternatives that use them cannot match yet.
- `grammar/antlr/ZamaniParserBridges.g4` connects references that had no
  owning rule to the rule that owns the construct. Each bridge should go once
  the referencing grammar uses the owning rule directly.
- The Java target cannot be compiled at this size (the class-file constant
  pool and method size limits are exceeded).
