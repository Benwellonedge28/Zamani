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

## Parsing test programs

`InterpreterParse.java` parses files with the generated lexer and the parser
loaded from `Zamani.interp`, without compiling the generated parser:

```sh
G=target/grammar/generated/java
mkdir -p target/grammar/classes
javac -cp antlr.jar -d target/grammar/classes $G/ZamaniLexer.java grammar/tools/InterpreterParse.java
java -Xss256m -Xmx4g -Dmode=SLL -cp antlr.jar:target/grammar/classes \
    InterpreterParse $G/Zamani.interp program src/frontend/parser/tests/fixtures/root.zm
```

After adding keyword tokens, regenerate the list of keywords that are also
valid names with `python3 grammar/tools/gen_contextual_keywords.py`.

## Hidden rules

ANTLR keeps the first definition of a rule it meets while merging imported
grammars (depth first, in import order) and silently drops later ones. When a
later definition differs, the parser does not accept that syntax. To list
them:

```sh
python3 grammar/tools/build_grammar.py --hidden-rules
```

## Current state

- ANTLR generates the lexer and parser with no errors.
- Every token name that parser rules use has a lexer rule, apart from five
  placeholders in `core/compilation-unit.g4` (`CONSTRAINT_DECLARATION`,
  `PREFERENCE_DECLARATION`, `EXTERN_DECLARATION`, `LANGUAGE_DECLARATION`,
  `TEMPORAL_STATEMENT`) whose constructs no grammar defines yet.
- Keyword tokens are also valid names, apart from 81 reserved and primitive
  type spellings listed in `core/contextual-keywords.g4`, which is generated
  from the lexer's token list. The test programs use words such as `value`,
  `input`, `result` and `data` as names.
- `antlr/ZamaniParserBridges.g4` connects references that had no owning rule
  to the rule that owns the construct. Each bridge should go once the
  referencing grammar uses the owning rule directly.
- `--hidden-rules` reports 224 rules whose hidden definitions differ from the
  ones in use.
- These parse without errors: `let` and `let mut` bindings, functions,
  `import a::b;`, struct literals, `as` casts, `if`/`else` without
  parentheses, `for i in 0..10`, `pub module a { ... }`, the root module test
  program (`src/frontend/parser/tests/fixtures/root.zm`) and the source
  snippets in the Rust parser's domain tests.
- Parsing is slow. The grammar is large enough that each new prediction
  decision costs about a second, and full-context prediction on the HDL and
  quantum test programs runs for more than 15 minutes. Use SLL prediction
  for spot checks. The Java target cannot be compiled at this size (the
  class-file constant pool and method size limits are exceeded); the ANTLR
  interpreter loading `Zamani.interp` works.
