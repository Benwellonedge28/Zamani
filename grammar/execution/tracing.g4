/*
 * ============================================================================
 * Zamani Universal Programming Language
 * ============================================================================
 *
 * File:
 *     grammar/execution/tracing.g4
 *
 * Grammar:
 *     Tracing
 *
 * Status:
 *     Production execution-tracing grammar component
 *
 * Baseline:
 *     Rust 1.97 / Rust 1.97.1
 *     Rust 2021
 *     safe Rust only
 *
 * ============================================================================
 * PURPOSE
 * ============================================================================
 *
 * This grammar defines SOURCE-LEVEL TRACING INTENT.
 *
 * It describes what execution information a Zamani program requests to make
 * observable through traces, spans, events, correlation, attributes,
 * propagation, sampling, filtering, retention, privacy, provenance and
 * related tracing policy.
 *
 * It does NOT implement:
 *
 *     - tracing;
 *     - event collection;
 *     - span storage;
 *     - exporters;
 *     - telemetry transports;
 *     - runtime instrumentation;
 *     - clock access;
 *     - hardware counters;
 *     - distributed tracing infrastructure;
 *     - sampling algorithms;
 *     - trace databases;
 *     - profiling;
 *     - scheduling;
 *     - routing;
 *     - resource allocation;
 *     - runtime execution.
 *
 * The grammar expresses intent only.
 *
 * ============================================================================
 * ARCHITECTURAL POSITION
 * ============================================================================
 *
 *     Zamani source
 *          |
 *          v
 *     ZamaniLexer
 *          |
 *          v
 *     canonical parser
 *          |
 *          v
 *     domain-neutral AST
 *          |
 *          v
 *     semantic analysis
 *          |
 *          +--> tracing intent validation
 *          +--> effect analysis
 *          +--> capability analysis
 *          +--> resource analysis
 *          +--> privacy/security analysis
 *          +--> portability analysis
 *          |
 *          v
 *     canonical semantic representation
 *          |
 *          +--> classical semantic/IR
 *          +--> quantum::ir
 *          +--> HDL/hardware representation
 *          +--> distributed representation
 *          |
 *          v
 *     optimization / lowering
 *          |
 *          v
 *     runtime realization
 *          |
 *          +--> trace collection
 *          +--> span correlation
 *          +--> event export
 *          +--> observability infrastructure
 *
 * Tracing is therefore metadata/observability intent.
 *
 * It is NOT a semantic IR.
 *
 * ============================================================================
 * CRITICAL REPOSITORY INTEGRATION DECISION
 * ============================================================================
 *
 * The repository already contains:
 *
 *     grammar/execution/observability.g4
 *
 * That file currently contains generic rules named:
 *
 *     traceClause
 *     spanClause
 *
 * Therefore this file MUST NOT define those same generic rule names.
 *
 * This file instead exposes:
 *
 *     tracingConstruct
 *
 * and uses names prefixed with:
 *
 *     tracing*
 *
 * This avoids:
 *
 *     - ANTLR rule-name collisions;
 *     - competing tracing authorities;
 *     - circular grammar dependencies;
 *     - forced modification of this file when observability.g4 evolves.
 *
 * The intended long-term ownership is:
 *
 *     tracing.g4
 *         owns detailed tracing syntax
 *
 *     observability.g4
 *         owns general observability composition
 *
 *     runtime.g4
 *         delegates runtime tracing requests to tracingConstruct
 *
 *     execution.g4
 *         composes execution-domain syntax
 *
 * This file remains independently complete.
 *
 * ============================================================================
 * LEXER INTEGRATION
 * ============================================================================
 *
 * The repository's canonical lexer is:
 *
 *     grammar/antlr/ZamaniLexer.g4
 *
 * Its lexical vocabulary is assembled through:
 *
 *     grammar/lexer/tokens.g4
 *
 * Existing reserved token:
 *
 *     OBSERVE
 *
 * is used as the stable lexical entry point.
 *
 * The repository does NOT currently reserve:
 *
 *     TRACE
 *     SPAN
 *     EVENT
 *     ATTRIBUTE
 *     CORRELATION
 *     SAMPLING
 *     PROPAGATION
 *
 * as dedicated universal lexer tokens.
 *
 * This grammar therefore MUST NOT invent those tokens.
 *
 * The spellings:
 *
 *     trace
 *     span
 *     event
 *     attribute
 *     correlation
 *     sampling
 *     propagation
 *
 * are contextual identifiers validated by semantic analysis.
 *
 * This preserves the repository's existing single-lexer architecture.
 *
 * If a future language version promotes one of these spellings to a reserved
 * keyword, the compatibility process must update the lexer and this grammar
 * consistently. This file does not independently create the lexical change.
 *
 * ============================================================================
 * CANONICAL ENTRY FORM
 * ============================================================================
 *
 * The canonical source-level tracing entry point is:
 *
 *     observe trace ...
 *
 * or:
 *
 *     observe span ...
 *
 * Example:
 *
 *     observe trace computation with {
 *         name: "computation",
 *         correlation: execution,
 *         sampling: automatic,
 *         attributes: {
 *             workload: workload_id
 *         }
 *     };
 *
 * Example:
 *
 *     observe span operation for computation with {
 *         kind: internal,
 *         attributes: {
 *             operation: operation_name
 *         }
 *     };
 *
 * The exact semantic interpretation of names and policies is downstream.
 *
 * ============================================================================
 * OWNERSHIP
 * ============================================================================
 *
 * THIS FILE OWNS:
 *
 *     - tracing construct composition;
 *     - trace intent;
 *     - span intent;
 *     - trace-event intent;
 *     - span relationship intent;
 *     - correlation intent;
 *     - propagation intent;
 *     - sampling intent;
 *     - trace filtering intent;
 *     - trace attribute intent;
 *     - trace context intent;
 *     - trace privacy intent;
 *     - trace retention intent;
 *     - trace export intent;
 *     - trace provenance intent;
 *     - tracing requirements;
 *     - tracing capabilities;
 *     - tracing constraints;
 *     - tracing preferences;
 *     - tracing hints;
 *     - tracing lifecycle attachment;
 *     - tracing error/failure attachment.
 *
 * THIS FILE DOES NOT OWN:
 *
 *     - lexical definitions;
 *     - general expressions;
 *     - general types;
 *     - general statements;
 *     - general declarations;
 *     - general observability composition;
 *     - profiling;
 *     - metrics;
 *     - logging;
 *     - scheduling;
 *     - placement;
 *     - dispatch;
 *     - deployment;
 *     - runtime implementation;
 *     - distributed transport;
 *     - network transport;
 *     - persistence implementation;
 *     - security implementation;
 *     - cryptography;
 *     - hardware counters;
 *     - compiler optimization;
 *     - routing;
 *     - QEC;
 *     - ZQN;
 *     - HAL;
 *     - quantum::ir.
 *
 * ============================================================================
 * NON-CIRCULAR DEPENDENCY CONTRACT
 * ============================================================================
 *
 * This grammar imports only foundational parser grammars:
 *
 *     Core
 *     Types
 *     Expressions
 *
 * It MUST NOT import:
 *
 *     Execution
 *     Runtime
 *     Observability
 *     Scheduling
 *     Placement
 *     Dispatch
 *     Deployment
 *
 * merely to reuse concepts.
 *
 * This keeps Tracing independently composable.
 *
 * Intended dependency direction:
 *
 *     ZamaniLexer
 *          |
 *          v
 *        Core
 *          |
 *          +--> Types
 *          |
 *          +--> Expressions
 *          |
 *          v
 *       Tracing
 *          |
 *          v
 *   canonical parser composition
 *
 * ============================================================================
 * AST CONTRACT
 * ============================================================================
 *
 * The grammar maps to domain-neutral structural nodes.
 *
 * Conceptual representation:
 *
 *     TracingConstruct
 *       |
 *       +--> mode
 *       |     trace | span
 *       |
 *       +--> subject
 *       |
 *       +--> optional name
 *       |
 *       +--> optional relationship
 *       |
 *       +--> clauses[]
 *
 * Clauses conceptually map to:
 *
 *     TracePolicy
 *     SpanPolicy
 *     EventPolicy
 *     CorrelationPolicy
 *     PropagationPolicy
 *     SamplingPolicy
 *     FilterPolicy
 *     AttributePolicy
 *     ContextPolicy
 *     PrivacyPolicy
 *     RetentionPolicy
 *     ExportPolicy
 *     ProvenancePolicy
 *     Requirement
 *     CapabilityRequirement
 *     Constraint
 *     Preference
 *     Hint
 *
 * The exact Rust AST types are owned by:
 *
 *     src/frontend/ast/
 *
 * or the repository's canonical domain-neutral AST implementation.
 *
 * This grammar does NOT create:
 *
 *     TraceIR
 *     SpanIR
 *     RuntimeTraceIR
 *     DistributedTraceIR
 *
 * ============================================================================
 * SEMANTIC CONTRACT
 * ============================================================================
 *
 * Parser acceptance means only:
 *
 *     "the source has valid tracing syntax."
 *
 * It does NOT mean:
 *
 *     tracing capability exists;
 *     tracing can be collected;
 *     storage is available;
 *     an exporter exists;
 *     sampling is supported;
 *     propagation is supported;
 *     privacy policy can be satisfied;
 *     the target provides required observability capability.
 *
 * Those questions belong to semantic analysis, capability analysis, resource
 * analysis and runtime realization.
 *
 * ============================================================================
 * OBSERVABILITY NON-INTERFERENCE
 * ============================================================================
 *
 * Tracing MUST NOT change ordinary program semantics unless the program
 * explicitly requests semantics that include observability.
 *
 * In particular, tracing syntax must not silently:
 *
 *     - reorder computation;
 *     - change synchronization;
 *     - change quantum operations;
 *     - change HDL timing semantics;
 *     - alter resource ownership;
 *     - change numerical results;
 *     - change distributed consistency;
 *     - change exception semantics;
 *     - alter security policy.
 *
 * Runtime instrumentation MAY change performance or resource usage.
 *
 * That is an implementation property and MUST NOT silently change the
 * language-level meaning.
 *
 * ============================================================================
 * POCO-REAF
 * ============================================================================
 *
 * Program_Once_Compile_Once_Run_Everywhere_Anywhere_Forever
 *
 * Tracing syntax is target-independent.
 *
 * The same source-level tracing intent can be realized through:
 *
 *     CPU execution
 *     GPU execution
 *     FPGA execution
 *     ASIC execution
 *     QPU execution
 *     simulator execution
 *     embedded execution
 *     distributed execution
 *     cloud execution
 *     edge execution
 *     future execution substrates
 *
 * The grammar does not require any specific tracing backend.
 *
 * ============================================================================
 * SCALABILITY CONTRACT
 * ============================================================================
 *
 * There are NO grammar-level limits for:
 *
 *     traces;
 *     spans;
 *     events;
 *     attributes;
 *     contexts;
 *     correlations;
 *     trace links;
 *     parent relationships;
 *     distributed participants;
 *     execution domains;
 *     source files;
 *     workloads;
 *     operations;
 *     processes;
 *     tasks;
 *     threads;
 *     devices;
 *     nodes;
 *     qubits;
 *     tensor dimensions;
 *     memory;
 *     trace depth;
 *     trace width;
 *     trace size.
 *
 * In particular, this grammar contains no:
 *
 *     MAX_TRACES
 *     MAX_SPANS
 *     MAX_EVENTS
 *     MAX_ATTRIBUTES
 *     MAX_CONTEXTS
 *     MAX_TRACE_DEPTH
 *     MAX_TRACE_WIDTH
 *     MAX_TRACE_SIZE
 *     MAX_NODES
 *     MAX_DEVICES
 *     MAX_THREADS
 *     MAX_QUANTUM_OPERATIONS
 *
 * Repetition is represented structurally.
 *
 * Actual finite limits belong to:
 *
 *     compiler resource policy;
 *     runtime resource policy;
 *     telemetry backend;
 *     storage capacity;
 *     network capacity;
 *     target capabilities;
 *     deployment policy;
 *     explicitly declared resource constraints.
 *
 * These are NOT language-level tracing limits.
 *
 * ============================================================================
 * DISTRIBUTED TRACING
 * ============================================================================
 *
 * Distributed tracing is represented semantically through:
 *
 *     correlation;
 *     parent/child relationships;
 *     links;
 *     propagation;
 *     execution identity;
 *     logical participant identity.
 *
 * The grammar MUST NOT prescribe:
 *
 *     a specific tracing protocol;
 *     a specific network transport;
 *     a specific vendor;
 *     a fixed node count;
 *     a fixed topology.
 *
 * Protocol realization belongs to networking/runtime infrastructure.
 *
 * ============================================================================
 * QUANTUM INTEGRATION
 * ============================================================================
 *
 * Tracing may observe:
 *
 *     logical quantum operations;
 *     quantum circuit execution;
 *     measurements;
 *     classical feed-forward;
 *     QEC activity;
 *     resilience decisions;
 *     scheduling decisions;
 *     target realization;
 *     runtime outcomes.
 *
 * It MUST NOT redefine:
 *
 *     qubits;
 *     gates;
 *     quantum states;
 *     measurements;
 *     quantum::ir;
 *     physical topology;
 *     routing;
 *     QEC;
 *     ZQN.
 *
 * The relationship remains:
 *
 *     quantum source
 *          |
 *          v
 *     semantic quantum model
 *          |
 *          v
 *     quantum::ir
 *          |
 *          +--> tracing metadata/provenance
 *
 * Tracing remains orthogonal to quantum semantics.
 *
 * ============================================================================
 * CLASSICAL / HDL / HYBRID INTEGRATION
 * ============================================================================
 *
 * Tracing can attach to:
 *
 *     classical functions;
 *     classical operations;
 *     quantum operations;
 *     hybrid boundaries;
 *     HDL simulation;
 *     hardware realization;
 *     accelerator execution;
 *     distributed execution;
 *     AI pipelines;
 *     data pipelines;
 *     networking;
 *     security operations.
 *
 * The grammar does not enumerate these domains.
 *
 * Domain identity remains semantic.
 *
 * ============================================================================
 * PRIVACY / SECURITY CONTRACT
 * ============================================================================
 *
 * Trace data may contain sensitive information.
 *
 * The grammar therefore supports declarative:
 *
 *     privacy;
 *     classification;
 *     redaction;
 *     retention;
 *     export restrictions;
 *     integrity requirements.
 *
 * The grammar does NOT implement redaction or encryption.
 *
 * Security analysis/runtime policy determines whether a requested trace
 * policy is permitted.
 *
 * A tracing request MUST NOT silently bypass:
 *
 *     security policy;
 *     privacy policy;
 *     data-classification policy;
 *     access-control policy.
 *
 * ============================================================================
 * PROVENANCE CONTRACT
 * ============================================================================
 *
 * Tracing should preserve source provenance when a trace construct corresponds
 * to source code.
 *
 * Runtime-generated events may additionally contain runtime provenance.
 *
 * The grammar itself does not define source-map storage.
 *
 * Source locations remain owned by the repository source-map contract.
 *
 * ============================================================================
 * DETERMINISM CONTRACT
 * ============================================================================
 *
 * Parsing of tracing syntax is deterministic.
 *
 * Tracing syntax MUST NOT depend on:
 *
 *     hardware;
 *     runtime state;
 *     network state;
 *     wall-clock time;
 *     randomness;
 *     device enumeration;
 *     thread scheduling.
 *
 * Runtime trace event order may naturally depend on concurrent execution.
 *
 * That runtime behavior is distinct from parser determinism.
 *
 * If deterministic trace ordering is requested, it must be represented as an
 * explicit semantic policy and validated downstream.
 *
 * ============================================================================
 * SAFE RUST CONTRACT
 * ============================================================================
 *
 * This grammar contains no Rust actions.
 *
 * Therefore it introduces no Rust unsafe operation.
 *
 * Downstream implementation MUST support:
 *
 *     Rust 1.97
 *     Rust 1.97.1
 *     Rust 2021
 *
 * and MUST use safe Rust only.
 *
 * Tracing implementation MUST NOT require:
 *
 *     unsafe;
 *     raw-pointer instrumentation;
 *     undefined behavior;
 *     architecture-specific memory assumptions.
 *
 * ============================================================================
 * DIAGNOSTIC CONTRACT
 * ============================================================================
 *
 * Syntax errors are parser diagnostics.
 *
 * Semantic errors are downstream diagnostics.
 *
 * Examples of downstream conditions include:
 *
 *     missing tracing capability;
 *     unsupported propagation;
 *     invalid privacy policy;
 *     unsatisfied resource requirement;
 *     unsupported sampling policy;
 *     invalid correlation scope;
 *     unsupported export policy;
 *     forbidden sensitive attribute.
 *
 * These must remain distinguishable from syntax errors.
 *
 * ============================================================================
 * PUBLIC COMPOSITION RULE
 * ============================================================================
 *
 * The sole public entry point of this grammar is:
 *
 *     tracingConstruct
 *
 * Consumers should call this rule rather than depending on internal
 * tracing rules.
 *
 * This gives the file an independent completion boundary.
 *
 * ============================================================================
 */

parser grammar Tracing;

options {
    tokenVocab = ZamaniLexer;
}

import Core, Types, Expressions;


/*
 * ============================================================================
 * 1. PUBLIC ENTRY POINT
 * ============================================================================
 *
 * Stable integration boundary:
 *
 *     tracingConstruct
 *
 * Canonical forms:
 *
 *     observe trace ...
 *     observe span ...
 *
 * The OBSERVE token is already part of the canonical Zamani lexer.
 *
 * `trace` and `span` remain contextual identifiers.
 * ============================================================================
 */

tracingConstruct
    : OBSERVE tracingMode tracingSubject? tracingAttachment* tracingBody? tracingTerminator?
    ;


/*
 * ============================================================================
 * 2. MODE
 * ============================================================================
 *
 * Standard modes:
 *
 *     trace
 *     span
 *
 * The spelling is validated semantically.
 *
 * This intentionally remains extensible without adding a lexer keyword.
 * ============================================================================
 */

tracingMode
    : tracingTraceWord
    | tracingSpanWord
    ;

tracingTraceWord
    : identifier
    ;

tracingSpanWord
    : identifier
    ;


/*
 * ============================================================================
 * 3. SUBJECT
 * ============================================================================
 *
 * The subject identifies an abstract computation or execution entity.
 *
 * It may be:
 *
 *     a named computation;
 *     a function;
 *     a task;
 *     a pipeline;
 *     a quantum computation;
 *     a hybrid computation;
 *     a hardware/software computation;
 *     a distributed activity;
 *     an arbitrary expression.
 *
 * Physical machine identity is not implied.
 * ============================================================================
 */

tracingSubject
    : expression
    ;


/*
 * ============================================================================
 * 4. ATTACHMENTS
 * ============================================================================
 *
 * Attachments allow tracing intent to be associated with an execution entity
 * without requiring a fixed closed vocabulary.
 *
 * `for`, `as`, `when`, and `where` are existing lexical tokens.
 * ============================================================================
 */

tracingAttachment
    : tracingForAttachment
    | tracingAsAttachment
    | tracingWhenAttachment
    | tracingWhereAttachment
    ;

tracingForAttachment
    : FOR expression
    ;

tracingAsAttachment
    : AS identifier
    ;

tracingWhenAttachment
    : WHEN expression
    ;

tracingWhereAttachment
    : WHERE expression
    ;


/*
 * ============================================================================
 * 5. BODY
 * ============================================================================
 *
 * A body contains zero or more declarative tracing clauses.
 *
 * No finite number of clauses is imposed.
 * ============================================================================
 */

tracingBody
    : LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 6. CLAUSE DISPATCH
 * ============================================================================
 *
 * The first identifier of each clause is interpreted semantically.
 *
 * Examples:
 *
 *     name: ...
 *     kind: ...
 *     parent: ...
 *     link: ...
 *     event: ...
 *     attribute: ...
 *     correlation: ...
 *     propagation: ...
 *     sampling: ...
 *     filter: ...
 *     privacy: ...
 *     retention: ...
 *     export: ...
 *     provenance: ...
 *     requires: ...
 *     capability: ...
 *     constraint: ...
 *     prefer: ...
 *     hint: ...
 *
 * No clause is permitted to bypass semantic validation.
 * ============================================================================
 */

tracingClause
    : tracingNamedClause
    | tracingAssignmentClause
    | tracingBlockClause
    ;


/*
 * ============================================================================
 * 7. NAMED CLAUSES
 * ============================================================================
 *
 * The identifier spelling is interpreted by semantic analysis.
 *
 * This avoids making every future tracing concept a lexer keyword.
 * ============================================================================
 */

tracingNamedClause
    : identifier COLON tracingValue
    ;


/*
 * ============================================================================
 * 8. ASSIGNMENT CLAUSES
 * ============================================================================
 */

tracingAssignmentClause
    : identifier ASSIGN tracingValue
    ;


/*
 * ============================================================================
 * 9. NESTED BLOCK CLAUSES
 * ============================================================================
 *
 * Nested blocks support scalable structured metadata:
 *
 *     attributes: {
 *         ...
 *     }
 *
 *     context: {
 *         ...
 *     }
 *
 *     privacy: {
 *         ...
 *     }
 *
 *     export: {
 *         ...
 *     }
 *
 * Nesting is not a machine-size limit.
 * ============================================================================
 */

tracingBlockClause
    : identifier COLON LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 10. VALUES
 * ============================================================================
 *
 * Values delegate to the normal Zamani expression grammar.
 *
 * This permits:
 *
 *     symbolic values;
 *     computed values;
 *     configuration values;
 *     resource expressions;
 *     names;
 *     literals;
 *     capability expressions;
 *     program-derived metadata.
 *
 * No fixed integer width is imposed here.
 * ============================================================================
 */

tracingValue
    : expression
    ;


/*
 * ============================================================================
 * 11. TRACE-SPECIFIC STRUCTURED ENTRY
 * ============================================================================
 *
 * This optional structure gives semantic analysis an unambiguous way to
 * recognize a trace declaration without requiring TRACE to become a lexer
 * keyword.
 *
 * Example:
 *
 *     observe trace computation with {
 *         ...
 *     };
 *
 * The generic body remains authoritative for extensibility.
 * ============================================================================
 */


/*
 * ============================================================================
 * 12. SEMANTIC TRACE CLAUSE CATEGORIES
 * ============================================================================
 *
 * The following comments define the reserved semantic vocabulary without
 * turning it into parser-level closed enumeration.
 *
 * TRACE IDENTITY:
 *
 *     name
 *     id
 *     kind
 *
 * SPAN RELATIONSHIPS:
 *
 *     parent
 *     link
 *     follows
 *     child
 *
 * EVENTS:
 *
 *     event
 *     start
 *     end
 *     state
 *     outcome
 *
 * ATTRIBUTES:
 *
 *     attribute
 *     attributes
 *     label
 *     labels
 *
 * CONTEXT:
 *
 *     context
 *     baggage
 *     correlation
 *     execution
 *
 * PROPAGATION:
 *
 *     propagation
 *     inject
 *     extract
 *     forward
 *
 * SAMPLING:
 *
 *     sampling
 *     sample
 *     rate
 *     condition
 *
 * FILTERING:
 *
 *     filter
 *     include
 *     exclude
 *
 * PRIVACY:
 *
 *     privacy
 *     classify
 *     redact
 *     sensitive
 *
 * RETENTION:
 *
 *     retention
 *     duration
 *     policy
 *
 * EXPORT:
 *
 *     export
 *     destination
 *     format
 *
 * PROVENANCE:
 *
 *     provenance
 *     source
 *     origin
 *
 * REQUIREMENTS:
 *
 *     requires
 *     capability
 *     resource
 *     constraint
 *
 * PREFERENCES:
 *
 *     prefer
 *     hint
 *
 * These are semantic concepts.
 *
 * The parser intentionally does not close the vocabulary.
 */


/*
 * ============================================================================
 * 13. EXPLICIT REQUIREMENT FORM
 * ============================================================================
 *
 * Existing lexical tokens make the common forms unambiguous.
 *
 * Examples:
 *
 *     observe trace computation with {
 *         requires capability("distributed.tracing")
 *     };
 *
 *     observe span operation with {
 *         requires resource(memory >= required_memory)
 *     };
 *
 * These requirements remain declarative.
 * ============================================================================
 */

tracingRequirementClause
    : REQUIRES tracingRequirement
    ;

tracingRequirement
    : CAPABILITY LPAREN expression RPAREN
    | RESOURCE LPAREN expression RPAREN
    | expression
    ;


/*
 * ============================================================================
 * 14. EXPLICIT PREFERENCE FORM
 * ============================================================================
 */

tracingPreferenceClause
    : PREFER tracingValue
    ;


/*
 * ============================================================================
 * 15. EXPLICIT HINT FORM
 * ============================================================================
 */

tracingHintClause
    : HINT tracingValue
    ;


/*
 * ============================================================================
 * 16. EXPLICIT CONSTRAINT FORM
 * ============================================================================
 */

tracingConstraintClause
    : CONSTRAINT tracingValue
    ;


/*
 * ============================================================================
 * 17. SEMANTIC POLICY HELPERS
 * ============================================================================
 *
 * These rules are provided as independently reusable structural forms.
 *
 * They do not force the consumer to use a closed list of policy names.
 * ============================================================================
 */

tracingPolicyValue
    : tracingValue
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 18. TRACE EVENT FORM
 * ============================================================================
 *
 * This is a structural form for an event attached to a trace/span.
 *
 * Example:
 *
 *     event: operation_completed
 *
 * or:
 *
 *     event: {
 *         name: operation_completed,
 *         outcome: success
 *     }
 *
 * The event itself is semantic metadata.
 *
 * It is not a runtime event implementation.
 * ============================================================================
 */

tracingEventClause
    : identifier COLON tracingEventValue
    ;

tracingEventValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 19. SPAN RELATIONSHIP FORM
 * ============================================================================
 *
 * Relationships may be:
 *
 *     parent;
 *     child;
 *     link;
 *     follows;
 *     causal;
 *     correlated;
 *
 * The exact semantics are downstream.
 *
 * No fixed graph size is imposed.
 * ============================================================================
 */

tracingRelationshipClause
    : identifier COLON tracingRelationshipValue
    ;

tracingRelationshipValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 20. CORRELATION FORM
 * ============================================================================
 *
 * Correlation may connect:
 *
 *     local executions;
 *     concurrent tasks;
 *     distributed processes;
 *     services;
 *     classical computation;
 *     quantum computation;
 *     HDL simulation;
 *     hardware realization;
 *     AI/data pipelines.
 *
 * Physical topology is not implied.
 * ============================================================================
 */

tracingCorrelationClause
    : identifier COLON tracingCorrelationValue
    ;

tracingCorrelationValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 21. PROPAGATION FORM
 * ============================================================================
 *
 * Propagation is semantic intent.
 *
 * It does not prescribe:
 *
 *     HTTP;
 *     TCP;
 *     UDP;
 *     gRPC;
 *     OTLP;
 *     vendor protocols;
 *     a particular network.
 * ============================================================================
 */

tracingPropagationClause
    : identifier COLON tracingPropagationValue
    ;

tracingPropagationValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 22. SAMPLING FORM
 * ============================================================================
 *
 * Sampling parameters are expressions.
 *
 * This permits:
 *
 *     fixed;
 *     adaptive;
 *     automatic;
 *     conditional;
 *     workload-dependent;
 *     capability-dependent;
 *     resource-dependent
 *
 * policies without a parser-level finite vocabulary.
 *
 * No maximum/minimum universal sampling rate is encoded here.
 * ============================================================================
 */

tracingSamplingClause
    : identifier COLON tracingSamplingValue
    ;

tracingSamplingValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 23. FILTER FORM
 * ============================================================================
 */

tracingFilterClause
    : identifier COLON tracingFilterValue
    ;

tracingFilterValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 24. ATTRIBUTE FORM
 * ============================================================================
 *
 * Attributes are intentionally expression-valued.
 *
 * There is no fixed attribute count.
 *
 * Attribute names remain semantic identifiers.
 *
 * Values can be:
 *
 *     literals;
 *     program values;
 *     symbolic values;
 *     computed values;
 *     resource values;
 *     metadata.
 * ============================================================================
 */

tracingAttributeClause
    : identifier COLON tracingAttributeValue
    ;

tracingAttributeValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 25. CONTEXT FORM
 * ============================================================================
 */

tracingContextClause
    : identifier COLON tracingContextValue
    ;

tracingContextValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 26. PRIVACY FORM
 * ============================================================================
 */

tracingPrivacyClause
    : identifier COLON tracingPrivacyValue
    ;

tracingPrivacyValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 27. RETENTION FORM
 * ============================================================================
 */

tracingRetentionClause
    : identifier COLON tracingRetentionValue
    ;

tracingRetentionValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 28. EXPORT FORM
 * ============================================================================
 *
 * Export destinations remain abstract.
 *
 * This grammar does not require:
 *
 *     Prometheus;
 *     OTLP;
 *     Kafka;
 *     files;
 *     databases;
 *     cloud providers;
 *     vendor APIs.
 *
 * Such implementations belong downstream.
 * ============================================================================
 */

tracingExportClause
    : identifier COLON tracingExportValue
    ;

tracingExportValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 29. PROVENANCE FORM
 * ============================================================================
 */

tracingProvenanceClause
    : identifier COLON tracingProvenanceValue
    ;

tracingProvenanceValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 30. ERROR / FAILURE ATTACHMENT
 * ============================================================================
 *
 * Tracing may describe which failures should become observable.
 *
 * It does not define the failure itself.
 *
 * Error semantics remain owned by the relevant semantic/runtime subsystem.
 * ============================================================================
 */

tracingFailureClause
    : identifier COLON tracingFailureValue
    ;

tracingFailureValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 31. LIFECYCLE ATTACHMENT
 * ============================================================================
 *
 * Tracing can observe lifecycle phases such as:
 *
 *     start;
 *     suspend;
 *     resume;
 *     complete;
 *     cancel;
 *     recover;
 *
 * The runtime owns actual lifecycle transitions.
 * ============================================================================
 */

tracingLifecycleClause
    : identifier COLON tracingLifecycleValue
    ;

tracingLifecycleValue
    : expression
    | LBRACE tracingClause* RBRACE
    ;


/*
 * ============================================================================
 * 32. EXECUTION CORRELATION
 * ============================================================================
 *
 * An execution may span multiple semantic domains.
 *
 * The grammar therefore permits an expression as the correlation identity.
 *
 * It does not impose a particular ID representation.
 * ============================================================================
 */

tracingExecutionCorrelation
    : identifier COLON expression
    ;


/*
 * ============================================================================
 * 33. TRACE TERMINATOR
 * ============================================================================
 */

tracingTerminator
    : SEMICOLON
    ;
