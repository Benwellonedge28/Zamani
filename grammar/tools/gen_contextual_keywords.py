"""Regenerate grammar/core/contextual-keywords.g4 from the lexer's token list.

Run build_grammar.py first; it writes ZamaniLexer.tokens. Every token whose
spelling is a word becomes an alternative of `contextualKeyword`, except the
reserved and primitive type spellings below.

    python3 grammar/tools/gen_contextual_keywords.py [path/to/ZamaniLexer.tokens]
"""
import re, sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
TOK = sys.argv[1] if len(sys.argv) > 1 else str(REPO / "target/grammar/generated/java/ZamaniLexer.tokens")
OUT = str(REPO / "grammar/core/contextual-keywords.g4")
RESERVED="""let var mut const fn return if else for in while loop break continue
match case when true false nil none null and or not
module import export use as from type struct enum trait impl class interface where
pub public private protected static this self super new
async await spawn yield try catch finally throw move _""".split()
PRIMITIVE="""i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f16 f32 f64 f128
bool int float str string char byte void""".split()
sym={};lit={}
for l in open(TOK):
    k,v=l.rstrip('\n').rsplit('=',1); v=int(v)
    if k.startswith("'"): lit.setdefault(v,[]).append(k[1:-1])
    else: sym[v]=k
alts=set(); held=[]
for v,ls in lit.items():
    for l in ls:
        if not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]*',l): continue
        if l.lower() in RESERVED or l.lower() in PRIMITIVE: held.append(l); continue
        s=sym.get(v)
        alts.add(s if s and not s.startswith('T__') else "'%s'"%l)
alts=sorted(alts,key=lambda a:a.strip("'").upper())
hdr=f"""/*
 * ============================================================================
 * Zamani Programming Language
 * ============================================================================
 *
 * File:
 *     grammar/core/contextual-keywords.g4
 *
 * Grammar:
 *     ContextualKeywords
 *
 * Role:
 *     Lists every keyword token that may also be used as a name.
 *     `identifier` (core/names.g4) accepts any of them, so these words act as
 *     keywords only where a grammar rule asks for them and remain valid names
 *     everywhere else (grammar/specification/lexical.md, sections 19 to 21:
 *     domain words stay identifiers; the reserved set stays small).
 *
 *     Only these spellings are reserved and never names:
 *
 *         core:       {' '.join(RESERVED[:24])}
 *                     {' '.join(RESERVED[24:])}
 *         primitive:  {' '.join(PRIMITIVE)}
 *
 *     The core list follows the core, module, declaration and control-flow
 *     keyword groups of src/frontend/lexer/token_kind.rs.
 *
 *     Generated from the lexer's token list; regenerate after adding
 *     keyword tokens.
 * ============================================================================
 */

parser grammar ContextualKeywords;

options {{
    tokenVocab = ZamaniLexer;
}}

contextualKeyword
    : """
open(OUT,'w').write(hdr+"\n    | ".join(alts)+"\n    ;\n")
print(len(alts),'alts; held',len(held))
