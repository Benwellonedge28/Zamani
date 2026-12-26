/**
 * ============================================================================
 * Zamani Universal Computing Language
 * ============================================================================
 *
 * File:
 *   grammar/hardware/qpu.g4
 *
 * Grammar kind:
 *   ANTLR4 parser grammar
 *
 * Rust target:
 *   Rust 1.97 / Rust 1.97.1
 *
 * Safety:
 *   Action-free grammar.
 *   No embedded Rust.
 *   No unsafe Rust.
 *
 * ============================================================================
 * PURPOSE
 * ============================================================================
 *
 * This grammar defines the SOURCE-LEVEL syntax for describing a Quantum
 * Processing Unit (QPU) as a machine-independent hardware capability contract.
 *
 * A QPU declaration may describe:
 *
 *   - quantum-processing capabilities;
 *   - supported quantum execution models;
 *   - logical resource requirements;
 *   - qubit resource requirements/capabilities;
 *   - operation/gate capabilities;
 *   - measurement capabilities;
 *   - reset capabilities;
 *   - dynamic-circuit capabilities;
 *   - classical-control capabilities;
 *   - parameterization capabilities;
 *   - precision requirements;
 *   - error/fidelity requirements;
 *   - timing/latency requirements;
 *   - connectivity requirements;
 *   - memory/interface capabilities;
 *   - execution/resource constraints;
 *   - preferences;
 *   - target-independent metadata;
 *   - extensible vendor/dialect properties.
 *
 * ============================================================================
 * THIS FILE OWNS
 * ============================================================================
 *
 *   - QPU declaration syntax;
 *   - QPU capability contracts;
 *   - QPU resource contracts;
 *   - QPU operation capability declarations;
 *   - QPU measurement/reset declarations;
 *   - QPU dynamic-execution declarations;
 *   - QPU logical/physical capability annotations;
 *   - QPU requirements;
 *   - QPU constraints;
 *   - QPU preferences;
 *   - QPU target references;
 *   - QPU implementation-independent properties;
 *   - QPU composition and relationships;
 *   - QPU extension properties.
 *
 * ============================================================================
 * THIS FILE DOES NOT OWN
 * ============================================================================
 *
 *   - lexical token definitions;
 *   - identifiers;
 *   - numeric literal recognition;
 *   - strings;
 *   - canonical AST representation;
 *   - quantum::ir;
 *   - quantum gate semantic definitions;
 *   - QEC algorithms;
 *   - ZQN/noise models;
 *   - calibration;
 *   - physical device discovery;
 *   - physical device IDs;
 *   - physical qubit numbering;
 *   - topology discovery;
 *   - routing;
 *   - placement;
 *   - scheduling;
 *   - optimization;
 *   - pulse generation;
 *   - backend drivers;
 *   - runtime dispatch;
 *   - resource accounting;
 *   - provider-specific execution APIs.
 *
 * ============================================================================
 * ARCHITECTURAL BOUNDARY
 * ============================================================================
 *
 * Source
 *   |
 *   v
 * ZamaniTokens
 *   |
 *   v
 * ZamaniHardwareParser
 *   |
 *   v
 * QPU syntax AST
 *   |
 *   v
 * semantic analysis
 *   |
 *   +--------------------------+
 *   |                          |
 *   v                          v
 * hardware capability model   quantum semantic model
 *   |                          |
 *   +------------+-------------+
 *                |
 *                v
 *       resource/capability
 *           resolution
 *                |
 *                v
 *     routing / optimization
 *                |
 *                v
 *           scheduling
 *                |
 *                v
 *        hardware HAL/runtime
 *
 * The grammar never directly selects a physical QPU.
 *
 * ============================================================================
 * QUANTUM IR BOUNDARY
 * ============================================================================
 *
 * The grammar describes syntax only.
 *
 * Quantum program semantics continue to flow through the canonical:
 *
 *   quantum::ir
 *
 * QPU declarations must not create a second quantum operation/gate/qubit IR.
 *
 * ============================================================================
 * POCO-REAF
 * ============================================================================
 *
 * Program_Once_Compile_Once_Run_Everywhere_Anywhere_Forever
 *
 * A source program may say:
 *
 *   qpu QuantumBackend {
 *       requires qubits >= required_qubits;
 *       requires capability.dynamic_circuit;
 *   }
 *
 * without saying:
 *
 *   - use device X;
 *   - use physical qubit 0;
 *   - use physical qubit 1;
 *   - use exactly N physical qubits;
 *   - use topology X;
 *   - use a particular vendor;
 *   - use a fixed calibration;
 *   - use a fixed clock;
 *   - use a fixed pulse duration.
 *
 * Those decisions belong to target resolution and runtime.
 *
 * ============================================================================
 * SCALABILITY
 * ============================================================================
 *
 * There are intentionally no:
 *
 *   MAX_QUBITS
 *   MAX_LOGICAL_QUBITS
 *   MAX_PHYSICAL_QUBITS
 *   MAX_GATES
 *   MAX_CIRCUIT_DEPTH
 *   MAX_CONNECTIONS
 *   MAX_SHOTS
 *   MAX_CHANNELS
 *   MAX_DEVICES
 *
 * or equivalent grammar-level limits.
 *
 * Quantities are expressions.
 * Collections are structurally unbounded by this grammar.
 * Physical capacity is resolved by the resource/capability system.
 *
 * ============================================================================
 * EXTENSIBILITY
 * ============================================================================
 *
 * Stable language concepts may receive dedicated tokens.
 *
 * Provider-, vendor-, technology-, experiment-, or future-specific concepts
 * should normally use qualified identifiers/properties rather than forcing a
 * new core grammar keyword.
 *
 * ============================================================================
 */

parser grammar ZamaniHardwareQpuParser;

options {
    tokenVocab = ZamaniTokens;
}


// ============================================================================
// 1. PUBLIC ENTRY POINT
// ============================================================================
//
// hardware.g4 delegates QPU declarations here.
//
// Conceptually:
//
//   hardwareItem
//       -> qpuDeclaration
//
// A QPU declaration is a hardware capability contract, not a device
// discovery statement.
//

qpuDeclaration
    : qpuAnnotation*
      qpuVisibility?
      qpuModifier*
      QPU
      IDENTIFIER
      qpuGenericParameters?
      qpuRequirementClause?
      qpuCapabilityClause?
      LBRACE
          qpuItem*
      RBRACE
    ;


// ============================================================================
// 2. VISIBILITY / MODIFIERS
// ============================================================================

qpuVisibility
    : PUBLIC
    | PRIVATE
    | PROTECTED
    | INTERNAL
    ;

qpuModifier
    : STATIC
    | CONST
    | EXTERN
    | FINAL
    | ABSTRACT
    | SEALED
    | PARTIAL
    ;


// ============================================================================
// 3. ANNOTATIONS
// ============================================================================
//
// Annotation names remain identifiers so the grammar does not need a
// permanent list of vendor/provider-specific annotations.
//

qpuAnnotation
    : AT
      IDENTIFIER
      (
          LPAREN
          qpuAnnotationArguments?
          RPAREN
      )?
    ;

qpuAnnotationArguments
    : qpuAnnotationArgument
      (
          COMMA
          qpuAnnotationArgument
      )*
    ;

qpuAnnotationArgument
    : IDENTIFIER
    | STRING
    | INTEGER
    | FLOAT
    | qpuQualifiedName
    | qpuExpression
    ;


// ============================================================================
// 4. GENERIC PARAMETERS
// ============================================================================
//
// Generic QPUs permit reusable declarations:
//
//   qpu GenericQpu<QubitCapacity, Precision> { ... }
//
// The parameters are semantic parameters, not parser-level limits.
//

qpuGenericParameters
    : LESS
      qpuGenericParameter
      (
          COMMA
          qpuGenericParameter
      )*
      GREATER
    ;

qpuGenericParameter
    : IDENTIFIER
      (
          COLON
          qpuGenericBound
      )?
      (
          ASSIGN
          qpuExpression
      )?
    ;

qpuGenericBound
    : qpuQualifiedName
    | qpuCapabilityReference
    ;


// ============================================================================
// 5. QPU BODY
// ============================================================================

qpuItem
    : qpuAnnotation* qpuQuantumModelDecl
    | qpuAnnotation* qpuQubitResourceDecl
    | qpuAnnotation* qpuLogicalQubitDecl
    | qpuAnnotation* qpuPhysicalQubitCapabilityDecl
    | qpuAnnotation* qpuOperationCapabilityDecl
    | qpuAnnotation* qpuGateSetDecl
    | qpuAnnotation* qpuMeasurementCapabilityDecl
    | qpuAnnotation* qpuResetCapabilityDecl
    | qpuAnnotation* qpuDynamicCircuitDecl
    | qpuAnnotation* qpuMidCircuitDecl
    | qpuAnnotation* qpuClassicalControlDecl
    | qpuAnnotation* qpuParameterizationDecl
    | qpuAnnotation* qpuConnectivityDecl
    | qpuAnnotation* qpuTimingDecl
    | qpuAnnotation* qpuPrecisionDecl
    | qpuAnnotation* qpuFidelityDecl
    | qpuAnnotation* qpuErrorRequirementDecl
    | qpuAnnotation* qpuMemoryDecl
    | qpuAnnotation* qpuInterfaceDecl
    | qpuAnnotation* qpuResourceDecl
    | qpuAnnotation* qpuCapabilityDecl
    | qpuAnnotation* qpuRequirementDecl
    | qpuAnnotation* qpuConstraintDecl
    | qpuAnnotation* qpuPreferenceDecl
    | qpuAnnotation* qpuTargetDecl
    | qpuAnnotation* qpuParameterDecl
    | qpuAnnotation* qpuConstantDecl
    | qpuAnnotation* qpuPropertyDecl
    | qpuAnnotation* qpuCompositionDecl
    | qpuAnnotation* qpuConnectionDecl
    | qpuAnnotation* qpuExtensionDecl
    | qpuAnnotation* qpuAssertion
    | qpuAnnotation* qpuUsingDecl
    ;


// ============================================================================
// 6. QUANTUM EXECUTION MODEL
// ============================================================================
//
// Examples of semantic values:
//
//   quantum_model = gate_model
//   quantum_model = annealing
//   quantum_model = measurement_based
//   quantum_model = hybrid
//
// New models remain expressible through qualified names.
//

qpuQuantumModelDecl
    : QUANTUM
      IDENTIFIER?
      qpuAssignmentBody
    ;


// ============================================================================
// 7. QUBIT RESOURCE CONTRACT
// ============================================================================
//
// IMPORTANT:
//
// This does NOT allocate physical qubits.
//
// Examples:
//
//   qubits >= workload_qubits;
//   qubits = required_qubits;
//   capacity >= algorithm_width;
//
// The semantic layer determines whether a target can satisfy the contract.
//

qpuQubitResourceDecl
    : QUBIT
      IDENTIFIER?
      qpuResourceBody
    ;

qpuLogicalQubitDecl
    : LOGICAL
      QUBIT
      IDENTIFIER?
      qpuResourceBody
    ;

qpuPhysicalQubitCapabilityDecl
    : PHYSICAL
      QUBIT
      IDENTIFIER?
      qpuCapabilityBody
    ;


// ============================================================================
// 8. OPERATION CAPABILITIES
// ============================================================================
//
// Operation names are identifiers/qualified names.
//
// This deliberately avoids embedding a permanent gate list into hardware.g4.
//
// Quantum semantic definitions remain owned by the quantum grammar/IR.
//

qpuOperationCapabilityDecl
    : OPERATION
      IDENTIFIER?
      qpuOperationBody
    ;

qpuOperationBody
    : LBRACE
      qpuOperationProperty*
      RBRACE
    ;

qpuOperationProperty
    : SUPPORTED
      ASSIGN
      qpuBooleanExpression
      SEMICOLON

    | COUNT_KW
      ASSIGN
      qpuExpression
      SEMICOLON

    | LATENCY
      ASSIGN
      qpuExpression
      SEMICOLON

    | DURATION
      ASSIGN
      qpuExpression
      SEMICOLON

    | FIDELITY
      ASSIGN
      qpuExpression
      SEMICOLON

    | ERROR
      ASSIGN
      qpuExpression
      SEMICOLON

    | PRECISION
      ASSIGN
      qpuExpression
      SEMICOLON

    | qpuKeyValue
      SEMICOLON
    ;


// ============================================================================
// 9. GATE SETS
// ============================================================================
//
// Gate names are qualified names.
//
// The grammar does not impose a fixed gate count.
//

qpuGateSetDecl
    : GATE
      IDENTIFIER?
      qpuGateSetBody
    ;

qpuGateSetBody
    : LBRACE
      qpuGateSetItem*
      RBRACE
    ;

qpuGateSetItem
    : qpuQualifiedName
      (
          ASSIGN
          qpuExpression
      )?
      SEMICOLON
    ;


// ============================================================================
// 10. MEASUREMENT
// ============================================================================

qpuMeasurementCapabilityDecl
    : MEASUREMENT
      IDENTIFIER?
      qpuCapabilityBody
    ;


// ============================================================================
// 11. RESET
// ============================================================================

qpuResetCapabilityDecl
    : RESET
      IDENTIFIER?
      qpuCapabilityBody
    ;


// ============================================================================
// 12. DYNAMIC CIRCUITS
// ============================================================================
//
// Dynamic execution is a capability contract.
//
// Scheduling and runtime semantics remain downstream.
//

qpuDynamicCircuitDecl
    : DYNAMIC
      CIRCUIT
      IDENTIFIER?
      qpuCapabilityBody
    ;

qpuMidCircuitDecl
    : MID
      CIRCUIT
      IDENTIFIER?
      qpuCapabilityBody
    ;


// ============================================================================
// 13. CLASSICAL CONTROL
// ============================================================================
//
// Describes whether the QPU interface permits classical feedback/control.
// It does not define the classical runtime itself.
//

qpuClassicalControlDecl
    : CLASSICAL
      CONTROL
      IDENTIFIER?
      qpuCapabilityBody
    ;


// ============================================================================
// 14. PARAMETERIZED OPERATIONS
// ============================================================================

qpuParameterizationDecl
    : PARAMETERIZED
      OPERATION
      IDENTIFIER?
      qpuParameterizationBody
    ;

qpuParameterizationBody
    : LBRACE
      qpuParameterizationProperty*
      RBRACE
    ;

qpuParameterizationProperty
    : PARAMETER
      ASSIGN
      qpuExpression
      SEMICOLON

    | PRECISION
      ASSIGN
      qpuExpression
      SEMICOLON

    | RANGE_KW
      ASSIGN
      qpuExpression
      SEMICOLON

    | SUPPORTED
      ASSIGN
      qpuBooleanExpression
      SEMICOLON

    | qpuKeyValue
      SEMICOLON
    ;


// ============================================================================
// 15. CONNECTIVITY
// ============================================================================
//
// Connectivity expresses a requirement/capability class.
//
// It must NOT encode a physical topology directly.
//
// Examples:
//
//   connectivity = all_to_all;
//   connectivity >= required_connectivity;
//   connectivity = symbolic_topology;
//
// Detailed topology realization belongs to hardware/topology/placement/routing.
//

qpuConnectivityDecl
    : CONNECTIVITY
      IDENTIFIER?
      qpuAssignmentBody
    ;


// ============================================================================
// 16. TIMING
// ============================================================================
//
// Timing values are expressions.
//
// No fixed unit, frequency, pulse duration, or clock is assumed by the parser.
//

qpuTimingDecl
    : TIMING
      IDENTIFIER?
      qpuTimingBody
    ;

qpuTimingBody
    : LBRACE
      qpuTimingProperty*
      RBRACE
    ;

qpuTimingProperty
    : LATENCY
      ASSIGN
      qpuExpression
      SEMICOLON

    | DURATION
      ASSIGN
      qpuExpression
      SEMICOLON

    | PERIOD
      ASSIGN
      qpuExpression
      SEMICOLON

    | FREQUENCY
      ASSIGN
      qpuExpression
      SEMICOLON

    | DEADLINE
      ASSIGN
      qpuExpression
      SEMICOLON

    | SETUP
      ASSIGN
      qpuExpression
      SEMICOLON

    | HOLD
      ASSIGN
      qpuExpression
      SEMICOLON

    | qpuKeyValue
      SEMICOLON
    ;


// ============================================================================
// 17. PRECISION
// ============================================================================

qpuPrecisionDecl
    : PRECISION
      IDENTIFIER?
      qpuAssignmentBody
    ;


// ============================================================================
// 18. FIDELITY
// ============================================================================
//
// Fidelity is a property/requirement, not a hard-coded threshold.
//
// The grammar deliberately permits:
//
//   fidelity >= required_fidelity;
//
// rather than:
//
//   fidelity >= 0.95
//
// A numerical threshold, when used, is source semantics and not a grammar
// limitation.
//

qpuFidelityDecl
    : FIDELITY
      IDENTIFIER?
      qpuAssignmentBody
    ;


// ============================================================================
// 19. ERROR REQUIREMENTS
// ============================================================================
//
// This does not implement QEC or ZQN.
//
// It expresses source-level requirements that downstream resilience/QEC/noise
// systems may consume.
//

qpuErrorRequirementDecl
    : ERROR
      IDENTIFIER?
      qpuRequirementBody
    ;


// ============================================================================
// 20. MEMORY / CLASSICAL INTERFACE
// ============================================================================
//
// Quantum memory semantics remain separate from physical memory realization.
//

qpuMemoryDecl
    : MEMORY
      IDENTIFIER?
      qpuResourceBody
    ;

qpuInterfaceDecl
    : INTERFACE
      IDENTIFIER
      qpuInterfaceBody
    ;

qpuInterfaceBody
    : LBRACE
      qpuInterfaceItem*
      RBRACE
    ;

qpuInterfaceItem
    : qpuPropertyDecl
    | qpuCapabilityDecl
    | qpuRequirementDecl
    | qpuConstraintDecl
    | qpuPreferenceDecl
    | qpuParameterDecl
    | qpuConnectionDecl
    ;


// ============================================================================
// 21. GENERIC RESOURCE CONTRACT
// ============================================================================

qpuResourceDecl
    : RESOURCE
      IDENTIFIER?
      qpuResourceBody
    ;

qpuResourceBody
    : LBRACE
      qpuResourceProperty*
      RBRACE
    ;

qpuResourceProperty
    : COUNT_KW
      ASSIGN
      qpuExpression
      SEMICOLON

    | CAPACITY
      ASSIGN
      qpuExpression
      SEMICOLON

    | MINIMUM
      ASSIGN
      qpuExpression
      SEMICOLON

    | MAXIMUM
      ASSIGN
      qpuExpression
      SEMICOLON

    | WIDTH
      ASSIGN
      qpuExpression
      SEMICOLON

    | DEPTH
      ASSIGN
      qpuExpression
      SEMICOLON

    | THROUGHPUT
      ASSIGN
      qpuExpression
      SEMICOLON

    | LATENCY
      ASSIGN
      qpuExpression
      SEMICOLON

    | qpuKeyValue
      SEMICOLON
    ;


// ============================================================================
// 22. CAPABILITIES
// ============================================================================

qpuCapabilityDecl
    : CAPABILITY
      IDENTIFIER?
      qpuCapabilityBody
    ;

qpuCapabilityBody
    : LBRACE
      qpuCapabilityProperty*
      RBRACE
    ;

qpuCapabilityProperty
    : SUPPORTED
      ASSIGN
      qpuBooleanExpression
      SEMICOLON

    | VERSION_KW
      ASSIGN
      qpuValue
      SEMICOLON

    | LEVEL
      ASSIGN
      qpuExpression
      SEMICOLON

    | PRECISION
      ASSIGN
      qpuExpression
      SEMICOLON

    | FIDELITY
      ASSIGN
      qpuExpression
      SEMICOLON

    | LATENCY
      ASSIGN
      qpuExpression
      SEMICOLON

    | qpuKeyValue
      SEMICOLON
    ;


// ============================================================================
// 23. REQUIREMENTS
// ============================================================================

qpuRequirementDecl
    : REQUIRE
      IDENTIFIER?
      qpuRequirementBody
    ;

qpuRequirementBody
    : LBRACE
      qpuRequirementProperty*
      RBRACE
    ;

qpuRequirementProperty
    : MINIMUM
      ASSIGN
      qpuExpression
      SEMICOLON

    | MAXIMUM
      ASSIGN
      qpuExpression
      SEMICOLON

    | AT_LEAST
      ASSIGN
      qpuExpression
      SEMICOLON

    | AT_MOST
      ASSIGN
      qpuExpression
      SEMICOLON

    | SUPPORTED
      ASSIGN
      qpuBooleanExpression
      SEMICOLON

    | qpuComparison
      SEMICOLON

    | qpuKeyValue
      SEMICOLON
    ;


// ============================================================================
// 24. TOP-LEVEL REQUIREMENT / CAPABILITY CLAUSES
// ============================================================================

qpuRequirementClause
    : REQUIRES
      qpuRequirementExpression
    ;

qpuCapabilityClause
    : PROVIDES
      qpuCapabilityExpression
    ;

qpuRequirementExpression
    : qpuExpression
    ;

qpuCapabilityExpression
    : qpuExpression
    ;


// ============================================================================
// 25. CONSTRAINTS
// ============================================================================

qpuConstraintDecl
    : CONSTRAINT
      IDENTIFIER?
      qpuConstraintBody
    ;

qpuConstraintBody
    : LBRACE
      qpuConstraintProperty*
      RBRACE
    ;

qpuConstraintProperty
    : qpuComparison
      SEMICOLON

    | SUPPORTED
      ASSIGN
      qpuBooleanExpression
      SEMICOLON

    | FORBIDDEN
      ASSIGN
      qpuBooleanExpression
      SEMICOLON

    | qpuKeyValue
      SEMICOLON
    ;


// ============================================================================
// 26. PREFERENCES
// ============================================================================

qpuPreferenceDecl
    : PREFERENCE
      IDENTIFIER?
      qpuPreferenceBody
    ;

qpuPreferenceBody
    : LBRACE
      qpuPreferenceProperty*
      RBRACE
    ;

qpuPreferenceProperty
    : PRIORITY
      ASSIGN
      qpuExpression
      SEMICOLON

    | WEIGHT
      ASSIGN
      qpuExpression
      SEMICOLON

    | PREFERRED
      ASSIGN
      qpuExpression
      SEMICOLON

    | qpuKeyValue
      SEMICOLON
    ;


// ============================================================================
// 27. TARGET REFERENCE
// ============================================================================
//
// A target reference is symbolic.
//
// It does not enumerate or discover a physical device.
//

qpuTargetDecl
    : TARGET
      IDENTIFIER?
      qpuAssignmentBody
    ;


// ============================================================================
// 28. PARAMETERS / CONSTANTS
// ============================================================================

qpuParameterDecl
    : PARAMETER
      IDENTIFIER
      (
          COLON
          qpuType
      )?
      (
          ASSIGN
          qpuExpression
      )?
      SEMICOLON
    ;

qpuConstantDecl
    : CONST
      IDENTIFIER
      COLON
      qpuType
      ASSIGN
      qpuExpression
      SEMICOLON
    ;


// ============================================================================
// 29. GENERIC PROPERTY
// ============================================================================
//
// Generic properties provide forward compatibility without making every new
// quantum technology a core language keyword.
//

qpuPropertyDecl
    : IDENTIFIER
      ASSIGN
      qpuValue
      SEMICOLON
    ;


// ============================================================================
// 30. COMPOSITION
// ============================================================================

qpuCompositionDecl
    : COMPOSE
      IDENTIFIER?
      qpuCompositionBody
    ;

qpuCompositionBody
    : LBRACE
      qpuCompositionItem*
      RBRACE
    ;

qpuCompositionItem
    : qpuQualifiedName
    | qpuPropertyDecl
    | qpuCapabilityDecl
    | qpuRequirementDecl
    ;


// ============================================================================
// 31. CONNECTIONS
// ============================================================================
//
// This is an abstract interface relationship.
//
// It does NOT perform physical routing.
//

qpuConnectionDecl
    : CONNECT
      qpuQualifiedName
      THIN_ARROW
      qpuQualifiedName
      SEMICOLON
    ;


// ============================================================================
// 32. EXTENSIONS
// ============================================================================
//
// Future/vendor-specific declarations remain structurally representable.
//

qpuExtensionDecl
    : EXTEND
      qpuQualifiedName
      qpuExtensionBody
    ;

qpuExtensionBody
    : LBRACE
      qpuExtensionItem*
      RBRACE
    ;

qpuExtensionItem
    : qpuPropertyDecl
    | qpuCapabilityDecl
    | qpuRequirementDecl
    | qpuConstraintDecl
    | qpuPreferenceDecl
    ;


// ============================================================================
// 33. ASSERTIONS
// ============================================================================

qpuAssertion
    : ASSERT
      LPAREN
      qpuExpression
      RPAREN
      SEMICOLON
    ;


// ============================================================================
// 34. USING
// ============================================================================

qpuUsingDecl
    : USING_KW
      qpuQualifiedName
      SEMICOLON
    ;


// ============================================================================
// 35. ASSIGNMENT BODY
// ============================================================================

qpuAssignmentBody
    : ASSIGN
      qpuValue
      SEMICOLON

    | LBRACE
      qpuPropertyItem*
      RBRACE
    ;

qpuPropertyItem
    : qpuPropertyDecl
    | qpuCapabilityDecl
    | qpuRequirementDecl
    | qpuConstraintDecl
    | qpuPreferenceDecl
    ;


// ============================================================================
// 36. VALUE MODEL
// ============================================================================
//
// This rule intentionally does not impose hardware-size limits.
//

qpuValue
    : STRING
    | INTEGER
    | FLOAT
    | qpuBooleanLiteral
    | qpuQualifiedName
    | qpuExpression
    | qpuList
    | qpuMap
    ;

qpuBooleanLiteral
    : TRUE
    | FALSE
    ;


// ============================================================================
// 37. LIST VALUES
// ============================================================================

qpuList
    : LBRACKET
      (
          qpuValue
          (
              COMMA
              qpuValue
          )*
      )?
      RBRACKET
    ;


// ============================================================================
// 38. MAP VALUES
// ============================================================================

qpuMap
    : LBRACE
      (
          qpuMapEntry
          (
              COMMA
              qpuMapEntry
          )*
      )?
      RBRACE
    ;

qpuMapEntry
    : qpuQualifiedName
      COLON
      qpuValue
    ;


// ============================================================================
// 39. QUALIFIED NAMES
// ============================================================================

qpuQualifiedName
    : IDENTIFIER
      (
          DOUBLE_COLON
          IDENTIFIER
      )*
    ;


// ============================================================================
// 40. TYPES
// ============================================================================
//
// Hardware/QPU type semantics are resolved by the common type system.
// This grammar does not create a parallel type system.
//

qpuType
    : qpuQualifiedName
    | INT
    | FLOAT
    | BOOL_TYPE
    | STRING
    | STR_TYPE
    ;


// ============================================================================
// 41. EXPRESSIONS
// ============================================================================
//
// Expressions are intentionally symbolic and unbounded.
//
// The semantic/type layer remains responsible for meaning and representability.
//

qpuExpression
    : qpuLogicalOrExpression
    ;

qpuLogicalOrExpression
    : qpuLogicalAndExpression
      (
          LOGICAL_OR
          qpuLogicalAndExpression
      )*
    ;

qpuLogicalAndExpression
    : qpuEqualityExpression
      (
          LOGICAL_AND
          qpuEqualityExpression
      )*
    ;

qpuEqualityExpression
    : qpuRelationalExpression
      (
          (
              EQUAL_EQUAL
            | NOT_EQUAL
          )
          qpuRelationalExpression
      )*
    ;

qpuRelationalExpression
    : qpuAdditiveExpression
      (
          (
              LESS
            | LESS_EQUAL
            | GREATER
            | GREATER_EQUAL
          )
          qpuAdditiveExpression
      )*
    ;

qpuAdditiveExpression
    : qpuMultiplicativeExpression
      (
          (
              PLUS
            | MINUS
          )
          qpuMultiplicativeExpression
      )*
    ;

qpuMultiplicativeExpression
    : qpuUnaryExpression
      (
          (
              STAR
            | SLASH
            | MODULO
          )
          qpuUnaryExpression
      )*
    ;

qpuUnaryExpression
    : (
          PLUS
        | MINUS
        | '!'
      )
      qpuUnaryExpression
    | qpuPrimaryExpression
    ;

qpuPrimaryExpression
    : qpuValueAtom
    | LPAREN qpuExpression RPAREN
    ;

qpuValueAtom
    : IDENTIFIER
    | INTEGER
    | FLOAT
    | STRING
    | TRUE
    | FALSE
    ;


// ============================================================================
// 42. BOOLEAN EXPRESSIONS
// ============================================================================

qpuBooleanExpression
    : qpuExpression
    ;


// ============================================================================
// 43. COMPARISONS
// ============================================================================

qpuComparison
    : qpuExpression
      (
          EQUAL_EQUAL
        | NOT_EQUAL
        | LESS
        | LESS_EQUAL
        | GREATER
        | GREATER_EQUAL
      )
      qpuExpression
    ;


// ============================================================================
// 44. RESOURCE / CAPABILITY REFERENCES
// ============================================================================

qpuCapabilityReference
    : qpuQualifiedName
    ;


// ============================================================================
// 45. GENERIC KEY/VALUE PROPERTY
// ============================================================================

qpuKeyValue
    : qpuQualifiedName
      ASSIGN
      qpuValue
    ;