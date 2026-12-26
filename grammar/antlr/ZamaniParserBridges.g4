/*
 * ============================================================================
 * Zamani Universal Programming Language
 * ============================================================================
 *
 * File:
 *     grammar/antlr/ZamaniParserBridges.g4
 *
 * Grammar:
 *     ZamaniParserBridges
 *
 * Role:
 *     Integration bridges for rule references that had no owner.
 *
 *     When the grammar was first built with ANTLR, many grammars referred to
 *     rules that no grammar defined. Usually the construct existed under a
 *     different name (for example `genericParameterList` versus
 *     `genericParameters`), or the reference named a cross-cutting concept
 *     (for example `constraint` or `policy`) whose owner uses a prefixed name.
 *
 *     Each rule here connects such a reference to the rule that owns the
 *     construct. Bridges own no new syntax: every alternative delegates to an
 *     existing rule. Where no owner existed, the bridge accepts the general
 *     construct the reference clearly expects (an expression, a qualified
 *     name, a block) and is marked PROVISIONAL.
 *
 *     A bridge should be removed once the referencing grammar is changed to
 *     use the owning rule directly, or once the owning grammar defines the
 *     rule itself. Keeping them in one file makes that work easy to review.
 *
 * ANTLR:
 *     ANTLR4 parser grammar, imported by grammar/antlr/ZamaniParser.g4.
 *     Rules defined in grammars imported earlier take precedence, so a
 *     bridge never overrides a real definition.
 * ============================================================================
 */

parser grammar ZamaniParserBridges;

options {
    tokenVocab = ZamaniLexer;
}

/* ============================================================================
 * 1. DOMAIN ENTRY POINTS EXPECTED BY ZamaniParser.g4
 * ============================================================================
 *
 * ZamaniParser.g4 dispatches every domain through a declaration, an
 * expression and a statement rule. These domains expose their constructs
 * under other names.
 */

coreDocumentation
    : DOC_BLOCK_COMMENT
    | DOC_LINE_COMMENT
    ;

modulePackageDeclaration
    : packageDeclaration
    ;

classicalStatement
    : classicalConstruct
    ;

aiStatement
    : aiConstruct
    ;

securityStatement
    : securityConstruct
    ;

securityExpression
    : expression
    ;

dataExpression
    : datasetExpression
    ;

networkingStatement
    : networkingConstruct
    ;

networkingExpression
    : expression
    ;

networkStatement
    : networkingConstruct
    ;

compileExpression
    : compileTimeExpression
    ;

compileTimeStatement
    : compileTimeStatementContext
    ;

macroStatement
    : macroInvocation
    ;

concurrencyStatement
    : concurrencyStatementConstruct
    ;

quantumErrorCorrectionStatement
    : quantumErrorCorrectionDeclaration
    | quantumErrorCorrectionOperation
    ;

/* ============================================================================
 * 2. METAPROGRAMMING
 * ============================================================================
 *
 * metaprogramming.g4 dispatches to generation and reflection entry points;
 * the owning grammars name their entry rules with a `Core` suffix.
 * reflection.g4 deliberately owns only expression syntax, so reflection
 * declarations and statements accept the reflection expression.
 */

item
    : sourceItem
    ;

generation
    : generationExpressionCore
    | generationDeclarationCore
    | generationStatementCore
    ;

generationExpression
    : generationExpressionCore
    ;

generationDeclaration
    : generationDeclarationCore
    ;

generationStatement
    : generationStatementCore
    ;

reflectionExpression
    : reflectionExpressionCore
    ;

reflectionDeclaration
    : reflectionExpressionCore
    ;

reflectionStatement
    : reflectionExpressionCore
    ;

typeLevelValueExpression
    : typeLevelValue
    ;

/* ============================================================================
 * 3. TYPES AND GENERICS
 * ============================================================================
 */

genericParameterList
    : genericParameters
    ;

genericArguments
    : genericTypeArguments
    ;

genericArgumentClause
    : genericTypeArguments
    ;

genericArgumentSuffix
    : genericTypeArguments
    ;

typeAnnotation
    : COLON typeExpression
    ;

typeConstraint
    : typeBound
    ;

unionType
    : typeUnion
    ;

typeClassProjection
    : typeClassReference
    ;

temporalType
    : temporalTypeConstructor
    ;

effectfulType
    : effectfulTypeClause
    ;

resourceType
    : resourceTypeQualifier
    ;

pointerQualifiers
    : pointerQualifier
    ;

typeFamilyEquation
    : typeFamilyInstance
    ;

/* ============================================================================
 * 4. DECLARATIONS, ATTRIBUTES AND EFFECTS
 * ============================================================================
 */

declarationAttributes
    : attribute+
    ;

declarationVisibility
    : visibilityModifier
    ;

interfaceDeclarationModifiers
    : interfaceDeclarationModifier
    ;

attributeBlock
    : attribute+
    ;

metadataBlock
    : metadata
    ;

effectClause
    : effectTypeClause
    ;

performStatement
    : performEffectOperationStatement
    ;

/*
 * PROVISIONAL: no grammar defines resumption or abortion of an effect, and
 * the lexer has no RESUME or ABORT token. The literals make `resume` and
 * `abort` keywords.
 */
resumeStatement
    : 'resume' expression? SEMICOLON
    ;

abortStatement
    : 'abort' expression? SEMICOLON
    ;

/* ============================================================================
 * 5. CROSS-CUTTING CONCEPTS REFERENCED BY hdl.g4
 * ============================================================================
 */

constraint
    : coreConstraint
    ;

capability
    : coreCapability
    ;

policy
    : corePolicy
    ;

contract
    : contractStatement
    ;

provenance
    : provenanceDeclaration
    ;

effect
    : effectUse
    ;

/* ============================================================================
 * 6. HDL
 * ============================================================================
 */

hdlLValue
    : hdlExpression
    ;

hdlExpressionList
    : hdlExpression (COMMA hdlExpression)*
    ;

hdlArgumentList
    : hdlExpression (COMMA hdlExpression)*
    ;

hdlAssignmentOperator
    : assignmentOperator
    ;

/* PROVISIONAL: generate-for variables are declared with a named kind. */
hdlVariableKind
    : identifier
    ;

hdlKeyword
    : identifier
    ;

hdlModuleMemberCore
    : declaration
    | statement
    ;

hdlVerificationIntent
    : hdlVerificationDeclaration
    ;

hdlParallelRequirementClause
    : hdlParallelismRequirementClause
    ;

/*
 * hdl.g4 says HDL procedural statements reuse the universal statement
 * model, so its statement forms delegate to the general statements.
 */
hdlAssignment
    : hdlSignalAssignment
    ;

hdlIfStatement
    : ifStatement
    ;

hdlCaseStatement
    : matchStatement
    ;

hdlForStatement
    : forStatement
    ;

hdlWhileStatement
    : whileStatement
    ;

hdlRepeatStatement
    : loopStatement
    ;

hdlExpressionStatement
    : expressionStatement
    ;

/* ============================================================================
 * 7. HARDWARE AND RESOURCES
 * ============================================================================
 */

hardwareQuantumDeviceDeclaration
    : hardwareQuantumResourceDeclaration
    ;

hardwareFpgaRequirementSection
    : hardwareFpgaRequirementDecl
    ;

hardwareFpgaCapabilitySection
    : hardwareFpgaCapabilityDecl
    ;

hardwareAsicRequirementStatement
    : hardwareAsicRequirementDecl
    ;

hardwarePropertyStatement
    : qualifiedName ASSIGN expression SEMICOLON
    ;

hardwareLogicalOperator
    : hardwareConstraintLogicalOperator
    ;

hardwareRelationOperator
    : hardwareTargetRelationOperator
    ;

resourcePerformanceConditionalGroup
    : resourcePerformanceGroup
    ;

resourceConstraint
    : resourceConstraintStatement
    ;

resourcePreference
    : resourcePreferenceStatement
    ;

resourceHint
    : resourceHintStatement
    ;

resourceCapability
    : resourceCapabilityStatement
    ;

/* ============================================================================
 * 8. CONCURRENCY AND DISTRIBUTION
 * ============================================================================
 */

taskConstruct
    : taskExpression
    | taskSpawnStatement
    | taskAwaitStatement
    | taskParallelStatement
    ;

channelConstruct
    : channelDeclaration
    | channelStatement
    | channelExpression
    ;

synchronizationMemoryOrder
    : memoryOrder
    ;

distributedBlock
    : LBRACE distributedBlockContent RBRACE
    ;

/* ============================================================================
 * 9. AI
 * ============================================================================
 */

aiDifferentiationConstruct
    : aiDifferentiableConstruct
    ;

transferLearningConstruct
    : aiTransferLearningConstruct
    ;

reinforcementLearningConstruct
    : reinforcementConstruct
    ;

aiEvidenceStatement
    : evidenceExpression SEMICOLON
    ;

embeddedAIConstruct
    : embeddedConstruct
    ;

symbolicConstruct
    : aiSymbolicConstruct
    ;

evidenceReference
    : evidenceExpression
    ;

provenanceReference
    : provenanceExpression
    ;

expressionCore
    : expression
    ;

/* ============================================================================
 * 10. DATA
 * ============================================================================
 */

dataConstraint
    : dataConstraintStmt
    ;

dataQueryExpressionList
    : dataQueryExpression (COMMA dataQueryExpression)*
    ;

qualifiedDataName
    : qualifiedName
    ;

persistenceScopeClause
    : persistenceScope
    ;

provenanceSubject
    : qualifiedName
    ;

provenanceMember
    : dataProvenanceMember
    ;

derivationAttribute
    : generationAttribute
    ;

reproducibilityAttribute
    : reproducibilityProfile
    ;

lineageAttribute
    : attribute
    ;

/* ============================================================================
 * 11. COMPILATION, EXECUTION AND INTEROPERABILITY
 * ============================================================================
 */

qualifiedIdentifierExpression
    : qualifiedIdentifier
    ;

runtimeAdaptationPolicy
    : runtimeEscalationPolicy
    ;

rewindScalarExpression
    : rewindExpression
    ;

recoveryPolicyOption
    : recoveryRollbackOption
    ;

abiCallableBody
    : abiCallableSet
    ;

dataLayoutCompatibility
    : dataLayoutCapability
    ;

rustLinkageDeclaration
    : rustUseDeclaration
    ;

rustCompatibilityClause
    : runtimeCompatibilityClause
    ;

zigContainerBlock
    : zigContainerMembersBlock
    ;

capabilityFeatureReference
    : capabilityReference
    ;

vendorDialectDeclaration
    : dialectVendorDeclaration
    ;
