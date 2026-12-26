/*
 * ============================================================================
 * Zamani Universal Programming Language
 * ============================================================================
 *
 * File:
 *     grammar/dialects/dialects.g4
 *
 * Grammar:
 *     Dialects
 *
 * Role:
 *     Dialect domain composition grammar.
 *
 *     grammar/antlr/ZamaniParser.g4 expects every domain to expose a
 *     declaration, an expression and a statement entry rule. This grammar
 *     provides them for dialects by composing the dialect grammars in this
 *     folder. The design narrative for dialects is in README.md and
 *     overview.md in this folder.
 *
 *     Embedded foreign languages (sql.g4, xml.g4) are separate grammars and
 *     are not part of the core composition.
 *
 * ANTLR:
 *     ANTLR4 parser grammar, composed through grammar/Zamani.g4.
 * ============================================================================
 */

parser grammar Dialects;

options {
    tokenVocab = ZamaniLexer;
}

import
    Dialect,
    DialectExports,
    DialectImports,
    DialectExtensionPoints
;

/*
 * dialectDeclaration is owned by dialect.g4 (grammar Dialect).
 */

dialectStatement
    : dialectImport
    | dialectExportDeclaration
    ;

dialectExpression
    : dialectReference
    ;
