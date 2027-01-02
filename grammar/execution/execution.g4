/*
 * ============================================================================
 * Zamani Universal Programming Language
 * ============================================================================
 *
 * File:
 *     grammar/execution/execution.g4
 *
 * Grammar:
 *     Execution
 *
 * Role:
 *     Execution domain composition grammar.
 *
 *     grammar/antlr/ZamaniParser.g4 expects every domain to expose three
 *     entry rules: a declaration, an expression and a statement. This
 *     grammar provides them for the execution domain by composing the
 *     execution grammars in this folder. It owns no execution syntax of its
 *     own; each construct stays with the grammar file that defines it.
 *
 * ANTLR:
 *     ANTLR4 parser grammar, composed through grammar/Zamani.g4.
 * ============================================================================
 */

parser grammar Execution;

options {
    tokenVocab = ZamaniLexer;
}

import
    ExecutionContext,
    ExecutionEnvironments,
    ExecutionEntryPoints,
    Runtime,
    RuntimeCapabilities,
    Lifecycle,
    Deployment,
    Dispatch,
    ExecutionPlacement,
    ExecutionPolicies,
    Scheduling,
    ParallelExecution,
    DistributedExecution,
    ForkMergeExecution,
    SpeculativeExecution,
    ExecutionSynchronization,
    ExecutionTimelines,
    Checkpointing,
    Rewind,
    Recovery,
    Resilience,
    Observability,
    ExecutionObservation,
    Profiling,
    Tracing
;

/*
 * Execution declarations: named, top-level execution constructs.
 */
executionDeclaration
    : runtimeDeclaration
    | executionEnvironmentDeclaration
    | entryPointDeclaration
    | lifecycleDeclaration
    | deploymentDeclaration
    | dispatchDeclaration
    | distributedExecutionDeclaration
    | checkpointingDeclaration
    | recoveryDeclaration
    | resilienceDeclaration
    | observabilityDeclaration
    ;

/*
 * Execution statements: execution control inside a body.
 */
executionStatement
    : runtimeStatement
    | lifecycleStatement
    | checkpointingStatement
    | rewindStatement
    | recoveryStatement
    ;

/*
 * Execution expressions: execution constructs that produce a value.
 */
executionExpression
    : runtimeExpression
    | checkpointingExpression
    | recoveryExpression
    | parallelExecutionExpression
    ;
