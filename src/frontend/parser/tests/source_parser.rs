//! End-to-end tests for the production source parser.
//!
//! Every fixture in `tests/fixtures` is parsed from source text through the
//! standard lexer into a [`SourceFile`], and the resulting tree is checked
//! against what the fixture declares.

use super::Fixture;
use crate::frontend::lexer::token_kind::TokenKind;
use crate::frontend::parser::api::ParserService;
use crate::frontend::parser::config::ParserConfig;
use crate::frontend::parser::error::ParseErrorKind;
use crate::frontend::parser::grammar::expressions::{ExpressionSyntax, ExpressionSyntaxKind};
use crate::frontend::parser::grammar::patterns::PatternSyntaxKind;
use crate::frontend::parser::result::ParseStatus;
use crate::frontend::parser::source_parser::StandardParser;
use crate::frontend::parser::syntax::{
    ClauseKind, ElseBranch, Item, ItemKind, Name, PortDirection, ProcessKind, SourceFile,
    Statement, StatementKind, VariantPayload, Visibility,
};

fn parse(source: &str) -> SourceFile {
    let result = StandardParser.parse_source(source, &ParserConfig::default());
    assert_eq!(
        result.status(),
        ParseStatus::Complete,
        "source should parse cleanly; errors: {:#?}",
        result.errors()
    );
    result.into_value().expect("a complete parse has a value")
}

fn parse_fixture(fixture: Fixture) -> SourceFile {
    let source = std::fs::read_to_string(fixture.path()).expect("fixture is readable");
    parse(&source)
}

fn names(items: &[Item]) -> Vec<&str> {
    items
        .iter()
        .filter_map(|item| item.name().map(Name::as_str))
        .collect()
}

fn only_domain(file: &SourceFile) -> &[Statement] {
    let [item] = file.items.as_slice() else {
        panic!("expected one item, found {}", file.items.len());
    };
    let ItemKind::Domain(domain) = &item.kind else {
        panic!("expected a domain region, found {:?}", item.kind);
    };
    &domain.body.statements
}

fn identifier(expression: &ExpressionSyntax) -> &str {
    match &expression.kind {
        ExpressionSyntaxKind::Identifier { name } => name,
        other => panic!("expected an identifier, found {other:?}"),
    }
}

fn path(expression: &ExpressionSyntax) -> String {
    match &expression.kind {
        ExpressionSyntaxKind::Path { segments } => segments.join("::"),
        ExpressionSyntaxKind::Identifier { name } => name.clone(),
        other => panic!("expected a path, found {other:?}"),
    }
}

// -------------------------------------------------------------------------
// Fixtures
// -------------------------------------------------------------------------

#[test]
fn every_fixture_parses_without_errors() {
    for fixture in Fixture::ALL {
        let source = std::fs::read_to_string(fixture.path()).expect("fixture is readable");
        let result = StandardParser.parse_source(&source, &ParserConfig::default());
        assert_eq!(
            result.status(),
            ParseStatus::Complete,
            "{} failed: {:#?}",
            fixture.file_name(),
            result.errors()
        );
    }
}

#[test]
fn minimal_fixture_is_an_empty_unit() {
    assert!(parse_fixture(Fixture::Minimal).items.is_empty());
}

#[test]
fn classical_fixture_declares_its_types_functions_and_nested_module() {
    let file = parse_fixture(Fixture::Classical);
    let [module] = file.items.as_slice() else {
        panic!("expected one top-level module");
    };
    let ItemKind::Module(module) = &module.kind else {
        panic!("expected a module");
    };
    assert_eq!(module.name.as_str(), "classical_conformance");

    let items = module.items.as_deref().expect("inline module body");
    assert_eq!(
        names(items),
        [
            "Point",
            "Bounds",
            "Direction",
            "ORIGIN",
            "identity",
            "add",
            "subtract",
            "squared_distance",
            "absolute",
            "sum_range",
            "factorial",
            "first_or_identity",
            "expression_cases",
            "sum_values",
            "arithmetic",
            "run_examples",
        ]
    );

    let ItemKind::Enum(direction) = &items[2].kind else {
        panic!("expected Direction to be an enum");
    };
    assert_eq!(direction.variants.len(), 4);
    assert!(direction
        .variants
        .iter()
        .all(|variant| variant.payload == VariantPayload::Unit));

    let ItemKind::Function(identity) = &items[4].kind else {
        panic!("expected identity to be a function");
    };
    let generics = identity.generics.as_ref().expect("identity is generic");
    assert_eq!(generics.parameters[0].name, "T");
    assert_eq!(identity.parameters.len(), 1);
    assert!(identity.return_type.is_some());

    // The nested module's two functions are reachable through the walker.
    assert_eq!(file.item_count(), 1 + 16 + 2);
}

#[test]
fn classical_fixture_keeps_operator_precedence_and_casts() {
    let file = parse_fixture(Fixture::Classical);
    let mut found_cast = false;
    let mut found_struct_literal = false;

    file.walk_items(&mut |item| {
        let ItemKind::Function(function) = &item.kind else {
            return;
        };
        for statement in &function.body.statements {
            if let StatementKind::Let {
                value: Some(value), ..
            } = &statement.kind
            {
                visit_expression(value, &mut |expression| match &expression.kind {
                    ExpressionSyntaxKind::Cast { .. } => found_cast = true,
                    ExpressionSyntaxKind::StructLiteral { path, fields } => {
                        assert_eq!(path, &["Point"]);
                        assert_eq!(fields.len(), 2);
                        found_struct_literal = true;
                    }
                    _ => {}
                });
            }
        }
    });

    assert!(
        found_cast,
        "`factorial_value as i64` should parse as a cast"
    );
    assert!(
        found_struct_literal,
        "`Point {{ x: 3, y: 4 }}` should parse"
    );
}

#[test]
fn quantum_fixture_separates_parameters_from_operands() {
    let file = parse_fixture(Fixture::Quantum);
    let statements = only_domain(&file);

    let applies: Vec<_> = statements
        .iter()
        .filter_map(|statement| match &statement.kind {
            StatementKind::Apply {
                operation,
                parameters,
                operands,
            } => Some((
                path(operation),
                parameters.as_ref().map(Vec::len),
                operands.len(),
            )),
            _ => None,
        })
        .collect();

    assert_eq!(
        applies,
        [
            ("standard::hadamard".to_owned(), None, 1),
            ("standard::rotation".to_owned(), Some(1), 1),
            ("vendor::entangle".to_owned(), None, 2),
            ("future::adaptive_operation".to_owned(), Some(2), 2),
            ("algorithms::controlled_operation".to_owned(), Some(1), 2),
        ]
    );
}

#[test]
fn quantum_fixture_reads_measurement_destinations_and_options() {
    let file = parse_fixture(Fixture::Quantum);
    let measures: Vec<_> = only_domain(&file)
        .iter()
        .filter_map(|statement| match &statement.kind {
            StatementKind::Measure {
                targets,
                destination,
                options,
            } => Some((targets.len(), destination.is_some(), options.len())),
            _ => None,
        })
        .collect();

    assert_eq!(measures, [(1, true, 0), (1, false, 1), (2, false, 0)]);
}

#[test]
fn hybrid_fixture_reads_clauses_and_when_blocks() {
    let file = parse_fixture(Fixture::Hybrid);
    let ItemKind::Domain(domain) = &file.items[0].kind else {
        panic!("expected a domain region");
    };
    assert_eq!(domain.name.as_str(), "mixed_compute");

    let clauses: Vec<ClauseKind> = domain
        .body
        .statements
        .iter()
        .filter_map(|statement| match &statement.kind {
            StatementKind::Clause { kind, .. } => Some(*kind),
            _ => None,
        })
        .collect();
    assert_eq!(
        clauses,
        [
            ClauseKind::Requires,
            ClauseKind::Prefer,
            ClauseKind::Constraint,
            ClauseKind::Hint,
        ]
    );

    let when = domain
        .body
        .statements
        .iter()
        .find_map(|statement| match &statement.kind {
            StatementKind::When { condition, body } => Some((condition, body)),
            _ => None,
        })
        .expect("the fixture has a when block");
    assert_eq!(identifier(when.0), "measurement");
    assert_eq!(when.1.statements.len(), 2);
}

#[test]
fn hdl_fixture_reads_ports_and_processes() {
    let file = parse_fixture(Fixture::Hdl);
    let ItemKind::Module(module) = &file.items[0].kind else {
        panic!("expected a module");
    };
    let items = module.items.as_deref().expect("inline module body");

    let ports: Vec<_> = items
        .iter()
        .filter_map(|item| match &item.kind {
            ItemKind::Port(port) => Some((port.direction, port.name.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        ports,
        [
            (PortDirection::Input, "clk"),
            (PortDirection::Input, "data"),
            (PortDirection::Input, "enable"),
            (PortDirection::Output, "result"),
            (PortDirection::Signal, "state"),
            (PortDirection::Signal, "intermediate"),
        ]
    );

    let processes: Vec<_> = items
        .iter()
        .filter_map(|item| match &item.kind {
            ItemKind::Process(process) => Some(process),
            _ => None,
        })
        .collect();
    assert_eq!(processes.len(), 2);
    assert_eq!(processes[0].kind, ProcessKind::Combinational);
    assert!(processes[0].sensitivity.is_empty());
    assert_eq!(processes[1].kind, ProcessKind::Sequential);
    let event = &processes[1].sensitivity[0];
    assert_eq!(event.edge.as_ref().map(Name::as_str), Some("posedge"));
    assert_eq!(event.signal.as_str(), "clk");
}

#[test]
fn poco_reaf_fixture_reads_resources_and_placement_clauses() {
    let file = parse_fixture(Fixture::PocoReaf);
    let resources: Vec<_> = file
        .items
        .iter()
        .filter_map(|item| match &item.kind {
            ItemKind::Resource(resource) => Some((
                resource.name.as_str(),
                resource.ty.is_some(),
                resource.properties.len(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        resources,
        [
            ("compute", false, 0),
            ("memory", true, 0),
            ("accelerator", true, 0),
            ("qpu", true, 0),
            ("workload", false, 2),
        ]
    );

    let ItemKind::Domain(hybrid) = &file.items.last().expect("domain").kind else {
        panic!("expected the hybrid region last");
    };
    let requires = hybrid
        .body
        .statements
        .iter()
        .filter(|statement| {
            matches!(
                statement.kind,
                StatementKind::Clause {
                    kind: ClauseKind::Requires,
                    ..
                }
            )
        })
        .count();
    assert_eq!(requires, 5);
}

#[test]
fn root_fixture_keeps_module_tree_and_visibility() {
    let file = parse_fixture(Fixture::Root);
    let ItemKind::Module(root) = &file.items[0].kind else {
        panic!("expected a module");
    };
    let children = root.items.as_deref().expect("inline module body");
    assert_eq!(
        names(children),
        [
            "frontend",
            "semantic",
            "classical",
            "quantum",
            "hdl",
            "hybrid",
            "distributed",
            "data"
        ]
    );
    assert!(children
        .iter()
        .all(|item| item.visibility == Visibility::Public));

    let ItemKind::Module(frontend) = &children[0].kind else {
        panic!("expected frontend to be a module");
    };
    let nested = frontend.items.as_deref().expect("inline frontend body");
    assert_eq!(names(nested), ["lexer", "parser", "ast"]);
    assert!(nested.iter().all(|item| matches!(
        &item.kind,
        ItemKind::Module(module) if module.items.is_none()
    )));
}

// -------------------------------------------------------------------------
// Focused constructs
// -------------------------------------------------------------------------

#[test]
fn else_if_chains_nest() {
    let file = parse("fn f(x: i64) -> i64 { if x < 0 { return 0; } else if x > 9 { return 9; } else { return x; } }");
    let ItemKind::Function(function) = &file.items[0].kind else {
        panic!("expected a function");
    };
    let StatementKind::If {
        else_branch: Some(else_branch),
        ..
    } = &function.body.statements[0].kind
    else {
        panic!("expected an if statement with an else branch");
    };
    let ElseBranch::If(nested) = else_branch.as_ref() else {
        panic!("expected `else if`");
    };
    assert!(matches!(
        &nested.kind,
        StatementKind::If {
            else_branch: Some(branch),
            ..
        } if matches!(branch.as_ref(), ElseBranch::Block(_))
    ));
}

#[test]
fn conditions_do_not_swallow_the_body_as_a_struct_literal() {
    let file = parse("fn f(ready: bool) { while ready { ready = false; } }");
    let ItemKind::Function(function) = &file.items[0].kind else {
        panic!("expected a function");
    };
    let StatementKind::While { condition, body } = &function.body.statements[0].kind else {
        panic!("expected a while loop");
    };
    assert_eq!(identifier(condition), "ready");
    assert_eq!(body.statements.len(), 1);
}

#[test]
fn struct_literals_are_allowed_inside_parentheses_in_conditions() {
    parse("fn f() { if same(Point { x: 0, y: 0 }) { return; } }");
}

#[test]
fn let_bindings_split_the_type_annotation() {
    let file = parse("fn f() { let mut total: Vec<Vec<i64>> = empty(); var count = 0; }");
    let ItemKind::Function(function) = &file.items[0].kind else {
        panic!("expected a function");
    };

    let StatementKind::Let {
        mutable,
        pattern,
        ty,
        value,
    } = &function.body.statements[0].kind
    else {
        panic!("expected a let statement");
    };
    assert!(*mutable);
    assert!(matches!(&pattern.kind, PatternSyntaxKind::Identifier { name } if name == "total"));
    assert!(ty.is_some(), "nested generics with `>>` should parse");
    assert!(value.is_some());

    assert!(matches!(
        &function.body.statements[1].kind,
        StatementKind::Let {
            mutable: true,
            ty: None,
            ..
        }
    ));
}

#[test]
fn trailing_block_expression_needs_no_semicolon() {
    let file = parse("fn f(a: i64) -> i64 { a + 1 }");
    let ItemKind::Function(function) = &file.items[0].kind else {
        panic!("expected a function");
    };
    assert!(matches!(
        &function.body.statements[0].kind,
        StatementKind::Expression {
            terminated: false,
            ..
        }
    ));
}

#[test]
fn imports_support_aliases_and_globs() {
    let file = parse("use std::io as console; import quantum::*;");
    let ItemKind::Use(first) = &file.items[0].kind else {
        panic!("expected a use item");
    };
    assert_eq!(first.path.len(), 2);
    assert_eq!(first.alias.as_ref().map(Name::as_str), Some("console"));

    let ItemKind::Use(second) = &file.items[1].kind else {
        panic!("expected an import item");
    };
    assert!(second.glob);
}

#[test]
fn enum_variants_carry_payloads_and_discriminants() {
    let file = parse("enum Shape { Unit, Circle(f64), Rect { w: f64, h: f64 }, Other = 7 }");
    let ItemKind::Enum(shape) = &file.items[0].kind else {
        panic!("expected an enum");
    };
    assert!(
        matches!(shape.variants[1].payload, VariantPayload::Tuple(ref types) if types.len() == 1)
    );
    assert!(
        matches!(shape.variants[2].payload, VariantPayload::Struct(ref fields) if fields.len() == 2)
    );
    assert!(shape.variants[3].discriminant.is_some());
}

#[test]
fn domain_words_remain_usable_as_names() {
    // `apply`, `measure`, `input` and `requires` are contextual: followed by
    // something other than an operand they are ordinary names.
    parse("fn f(apply: i64, input: i64) -> i64 { let requires = apply + input; measure(requires); return requires; }");
}

#[test]
fn local_items_inside_blocks_are_items() {
    let file = parse("fn outer() { fn inner() {} inner(); }");
    assert_eq!(file.item_count(), 2);
}

#[test]
fn spans_cover_their_source_text() {
    let source = "module m { fn f() {} }";
    let file = parse(source);
    let span = file.items[0].span;
    assert_eq!(&source[span.start_byte()..span.end_byte()], source);

    let ItemKind::Module(module) = &file.items[0].kind else {
        panic!("expected a module");
    };
    let inner = module.items.as_deref().expect("body")[0].span;
    assert_eq!(&source[inner.start_byte()..inner.end_byte()], "fn f() {}");
}

// -------------------------------------------------------------------------
// Errors and recovery
// -------------------------------------------------------------------------

#[test]
fn a_malformed_statement_is_reported_once_and_parsing_continues() {
    let result = StandardParser.parse_source(
        "fn f() { let = 1; let ok = 2; } fn g() {}",
        &ParserConfig::default(),
    );

    assert_eq!(result.status(), ParseStatus::Failed);
    assert_eq!(result.errors().len(), 1, "{:#?}", result.errors());

    let file = result.value().expect("partial tree is kept");
    assert_eq!(names(&file.items), ["f", "g"]);
    let ItemKind::Function(f) = &file.items[0].kind else {
        panic!("expected a function");
    };
    assert_eq!(f.body.statements.len(), 1, "the valid statement survives");
}

#[test]
fn a_malformed_item_is_skipped_up_to_its_closing_brace() {
    let result = StandardParser.parse_source(
        "struct Broken { x: } fn after() {}",
        &ParserConfig::default(),
    );
    assert_eq!(result.errors().len(), 1, "{:#?}", result.errors());
    let file = result.value().expect("partial tree is kept");
    assert_eq!(names(&file.items), ["after"]);
}

#[test]
fn a_stray_closing_brace_at_top_level_is_reported_and_skipped() {
    let result = StandardParser.parse_source("} fn after() {}", &ParserConfig::default());
    assert_eq!(result.errors().len(), 1);
    assert_eq!(
        names(&result.value().expect("partial tree").items),
        ["after"]
    );
}

#[test]
fn a_missing_semicolon_is_an_unexpected_token() {
    let result =
        StandardParser.parse_source("fn f() { let x = 1 let y = 2; }", &ParserConfig::default());
    let error = &result.errors()[0];
    assert!(matches!(
        error.kind(),
        ParseErrorKind::UnexpectedToken { expected, .. } if expected.iter().any(|item| item == "`;`")
    ));
}

#[test]
fn unclosed_blocks_report_end_of_input() {
    let result = StandardParser.parse_source("fn f() {", &ParserConfig::default());
    assert!(result
        .errors()
        .iter()
        .any(|error| matches!(error.kind(), ParseErrorKind::UnexpectedEof { .. })));
}

#[test]
fn lexical_errors_fail_the_parse() {
    let result = StandardParser.parse_source("let s = \"unterminated", &ParserConfig::default());
    assert_eq!(result.status(), ParseStatus::Failed);
    assert!(matches!(
        result.errors()[0].kind(),
        ParseErrorKind::LexicalFailure { .. }
    ));
}

#[test]
fn deep_nesting_stops_with_an_error_instead_of_overflowing() {
    let depth = 10_000;
    let source = format!("fn f() {}{}", "{".repeat(depth), "}".repeat(depth + 1));
    let result = StandardParser.parse_source(&source, &ParserConfig::default());
    assert_eq!(result.status(), ParseStatus::Failed);
    assert!(!result.errors().is_empty());
}

#[test]
fn the_diagnostic_limit_stops_recovery() {
    let mut config = ParserConfig::default();
    config.limits.diagnostics =
        crate::frontend::lexer::config::ResourceLimit::at_most(2).expect("non-zero");
    let source = "fn f() { let = 1; let = 2; let = 3; let = 4; }";
    let result = StandardParser.parse_source(source, &config);
    assert!(result.errors().len() <= 3, "{:#?}", result.errors());
}

// -------------------------------------------------------------------------
// Service entry points
// -------------------------------------------------------------------------

#[test]
fn expression_entry_point_parses_one_expression() {
    let result = StandardParser.parse_expression("a + b * c", &ParserConfig::default());
    let expression = result.into_complete_value().expect("complete");
    assert!(matches!(
        expression.kind,
        ExpressionSyntaxKind::Binary { ref operator, .. } if operator == "+"
    ));
}

#[test]
fn expression_entry_point_rejects_trailing_input() {
    let result = StandardParser.parse_expression("a b", &ParserConfig::default());
    assert!(matches!(
        result.errors()[0].kind(),
        ParseErrorKind::TrailingInput { .. }
    ));
}

#[test]
fn type_entry_point_parses_one_type() {
    let result = StandardParser.parse_type("Vec<Option<i64>>", &ParserConfig::default());
    assert_eq!(
        result.status(),
        ParseStatus::Complete,
        "{:#?}",
        result.errors()
    );
}

#[test]
fn item_entry_point_parses_one_item() {
    let result = StandardParser.parse_item("pub fn f() {}", &ParserConfig::default());
    let item = result.into_complete_value().expect("complete");
    assert_eq!(item.visibility, Visibility::Public);
}

#[test]
fn token_entry_point_accepts_standard_tokens() {
    let tokens = crate::frontend::lexer::tokenize("fn f() {}").expect("lexes");
    assert_eq!(
        tokens
            .last()
            .map(crate::frontend::lexer::token::Token::kind),
        Some(TokenKind::Eof)
    );
    let result = StandardParser.parse_tokens(&tokens, &ParserConfig::default());
    assert_eq!(result.status(), ParseStatus::Complete);
}

#[test]
fn token_entry_point_rejects_streams_without_eof() {
    let tokens = crate::frontend::lexer::tokenize("fn f() {}").expect("lexes");
    let result = StandardParser.parse_tokens(&tokens[..tokens.len() - 1], &ParserConfig::default());
    assert!(matches!(
        result.errors()[0].kind(),
        ParseErrorKind::InvalidTokenStream { .. }
    ));
}

fn visit_expression(expression: &ExpressionSyntax, visit: &mut impl FnMut(&ExpressionSyntax)) {
    visit(expression);
    match &expression.kind {
        ExpressionSyntaxKind::Unary { operand, .. } => visit_expression(operand, visit),
        ExpressionSyntaxKind::Binary { left, right, .. } => {
            visit_expression(left, visit);
            visit_expression(right, visit);
        }
        ExpressionSyntaxKind::Group { expression } => visit_expression(expression, visit),
        ExpressionSyntaxKind::Cast { value, .. } => visit_expression(value, visit),
        ExpressionSyntaxKind::Call { callee, arguments } => {
            visit_expression(callee, visit);
            for argument in arguments {
                visit_expression(argument, visit);
            }
        }
        ExpressionSyntaxKind::StructLiteral { fields, .. } => {
            for field in fields {
                visit_expression(&field.value, visit);
            }
        }
        _ => {}
    }
}

#[test]
fn deep_expressions_stop_with_an_error_instead_of_overflowing() {
    let depth = 10_000;
    let source = format!(
        "fn f() {{ let x = {}1{}; }}",
        "(".repeat(depth),
        ")".repeat(depth)
    );
    let result = StandardParser.parse_source(&source, &ParserConfig::default());
    assert_eq!(result.status(), ParseStatus::Failed);
}

#[test]
fn the_deepest_accepted_program_fits_a_one_megabyte_stack() {
    use crate::frontend::parser::source_parser::DEFAULT_MAX_NESTING;

    let finished = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(|| {
            // The function body is one level; the rest are nested blocks.
            let blocks = DEFAULT_MAX_NESTING - 1;
            let source = format!("fn f() {{{}{}}}", "{".repeat(blocks), "}".repeat(blocks));
            let complete = StandardParser.parse_source(&source, &ParserConfig::default());
            assert_eq!(
                complete.status(),
                ParseStatus::Complete,
                "{:#?}",
                complete.errors()
            );

            let source = format!(
                "fn f() {{{}{}}}",
                "{".repeat(blocks + 1),
                "}".repeat(blocks + 1)
            );
            let too_deep = StandardParser.parse_source(&source, &ParserConfig::default());
            assert_eq!(too_deep.status(), ParseStatus::Failed);
        })
        .expect("thread starts")
        .join();
    assert!(finished.is_ok(), "parsing overflowed a 1 MiB stack");
}

#[test]
fn block_and_expression_nesting_share_one_bound() {
    use crate::frontend::parser::source_parser::DEFAULT_MAX_NESTING;

    let finished = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(|| {
            // Half the bound in blocks and the rest in parentheses would
            // exceed the stack if each had its own full bound.
            let blocks = DEFAULT_MAX_NESTING / 2;
            let parens = DEFAULT_MAX_NESTING;
            let source = format!(
                "fn f() {{{} let x = {}1{}; {}}}",
                "{".repeat(blocks),
                "(".repeat(parens),
                ")".repeat(parens),
                "}".repeat(blocks)
            );
            let result = StandardParser.parse_source(&source, &ParserConfig::default());
            assert_eq!(result.status(), ParseStatus::Failed);
        })
        .expect("thread starts")
        .join();
    assert!(finished.is_ok(), "parsing overflowed a 1 MiB stack");
}
