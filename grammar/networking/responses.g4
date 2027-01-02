/*
 * ============================================================================
 * Zamani Universal Programming Language
 * ============================================================================
 *
 * File:
 *     grammar/networking/responses.g4
 *
 * Grammar:
 *     NetworkingResponses
 *
 * Status:
 *     PRODUCTION NETWORKING COMPONENT GRAMMAR
 *
 * Purpose:
 *     Define reusable, first-class, target-independent NETWORK RESPONSE
 *     CONTRACTS.
 *
 * Rust baseline:
 *     Rust 1.97 / Rust 1.97.1
 *
 * Rust edition:
 *     2021
 *
 * Safety:
 *     - No embedded Rust
 *     - No actions
 *     - No semantic predicates
 *     - No unsafe code
 *     - No filesystem access
 *     - No network access
 *     - No hardware access
 *     - No runtime callbacks
 *     - No randomness
 *     - No environment inspection
 *
 * ============================================================================
 * ARCHITECTURAL POSITION
 * ============================================================================
 *
 *     Zamani source
 *          |
 *          v
 *     canonical ZamaniLexer
 *          |
 *          v
 *     canonical parser composition
 *          |
 *          v
 *     NetworkingResponses
 *          |
 *          v
 *     domain-neutral frontend AST
 *          |
 *          +--> name resolution
 *          +--> type analysis
 *          +--> effect analysis
 *          +--> capability analysis
 *          +--> resource analysis
 *          +--> security analysis
 *          +--> portability analysis
 *          +--> networking analysis
 *          +--> distributed analysis
 *          |
 *          v
 *     canonical semantic representation
 *          |
 *          +--> networking semantics
 *          +--> distributed semantics
 *          +--> classical semantics
 *          +--> hybrid semantics
 *          +--> hardware communication intent
 *          +--> quantum-related semantic metadata
 *          |
 *          v
 *     canonical IR / lowering
 *          |
 *          +--> classical representation
 *          +--> quantum::ir where quantum computation participates
 *          +--> networking/distributed representation
 *          +--> HDL/hardware representation
 *          |
 *          v
 *     optimization
 *          |
 *          v
 *     routing / discovery / placement / scheduling
 *          |
 *          v
 *     runtime / HAL / target realization
 *
 * THIS FILE NEVER:
 *
 *     - sends a response;
 *     - receives a response;
 *     - opens a socket;
 *     - selects a route;
 *     - selects a machine;
 *     - selects a CPU/GPU/FPGA/QPU;
 *     - allocates a network resource;
 *     - serializes data;
 *     - deserializes data;
 *     - authenticates;
 *     - authorizes;
 *     - performs cryptography;
 *     - performs service discovery;
 *     - performs scheduling;
 *     - constructs IR;
 *     - executes runtime code.
 *
 * ============================================================================
 * OWNERSHIP
 * ============================================================================
 *
 * THIS FILE OWNS:
 *
 *     - reusable network response declarations;
 *     - response declaration identity;
 *     - response contract bodies;
 *     - response contract properties;
 *     - response nested configuration;
 *     - response request relationships;
 *     - response message/schema references expressed through properties;
 *     - response source/destination intent expressed through properties;
 *     - response protocol/channel intent expressed through properties;
 *     - response status/outcome intent;
 *     - response error/failure intent;
 *     - response requirements;
 *     - response constraints;
 *     - response capabilities;
 *     - response preferences;
 *     - response policies;
 *     - response metadata;
 *     - stable parser entry points for response constructs;
 *     - reusable response references.
 *
 * THIS FILE DOES NOT OWN:
 *
 *     - message schema definitions;
 *     - message values;
 *     - endpoints;
 *     - addresses;
 *     - channels;
 *     - protocols;
 *     - services;
 *     - sockets;
 *     - transports;
 *     - serialization;
 *     - wire formats;
 *     - HTTP;
 *     - TCP;
 *     - UDP;
 *     - QUIC;
 *     - MQTT;
 *     - gRPC;
 *     - MPI;
 *     - RDMA;
 *     - routing;
 *     - scheduling;
 *     - topology;
 *     - distributed placement;
 *     - node membership;
 *     - replication;
 *     - consensus;
 *     - security implementation;
 *     - cryptographic implementation;
 *     - hardware discovery;
 *     - resource allocation;
 *     - runtime execution;
 *     - quantum gates;
 *     - quantum states;
 *     - QEC;
 *     - ZQN;
 *     - quantum::ir.
 *
 * ============================================================================
 * IMPORTANT OWNERSHIP BOUNDARY
 * ============================================================================
 *
 * grammar/networking/services.g4 already owns SERVICE-LOCAL response
 * declarations:
 *
 *     networkServiceResponseDeclaration
 *
 * and service-local response references.
 *
 * Those constructs describe responses inside a service declaration.
 *
 * THIS FILE owns reusable, first-class response contracts that can be
 * referenced by:
 *
 *     - services;
 *     - requests;
 *     - channels;
 *     - distributed computation;
 *     - hybrid execution;
 *     - classical computation;
 *     - quantum/classical communication;
 *     - data pipelines;
 *     - AI systems;
 *     - hardware/software communication;
 *     - future networking domains.
 *
 * Therefore:
 *
 *     services.g4
 *         -> service-local response syntax
 *
 *     responses.g4
 *         -> reusable response contracts
 *
 * Neither grammar duplicates the other's declaration implementation.
 *
 * ============================================================================
 * REQUEST / RESPONSE RELATIONSHIP
 * ============================================================================
 *
 * A reusable response may refer to a reusable request:
 *
 *     response GetUserResult {
 *         request: api::GetUser;
 *         message: User;
 *     }
 *
 * This grammar records the relationship syntactically.
 *
 * Semantic analysis determines:
 *
 *     - whether the referenced request exists;
 *     - whether the request is compatible;
 *     - whether the response is legal for that request;
 *     - whether cardinality is valid;
 *     - whether the response direction is valid;
 *     - whether the referenced message/type is valid.
 *
 * The grammar itself performs none of those checks.
 *
 * ============================================================================
 * POCO-REAF CONTRACT
 * ============================================================================
 *
 * A response describes LOGICAL COMMUNICATION INTENT.
 *
 * It does not describe a physical realization.
 *
 * The same response may eventually be realized through:
 *
 *     - an in-process call;
 *     - shared memory;
 *     - IPC;
 *     - local messaging;
 *     - a network;
 *     - a distributed fabric;
 *     - an accelerator fabric;
 *     - CPU/GPU/FPGA communication;
 *     - quantum/classical communication;
 *     - HPC interconnects;
 *     - cloud infrastructure;
 *     - edge infrastructure;
 *     - future computational substrates.
 *
 * The source response contract remains independent of those realizations.
 *
 * ============================================================================
 * OPEN-WORLD DESIGN
 * ============================================================================
 *
 * This grammar deliberately does NOT enumerate:
 *
 *     HTTP
 *     HTTPS
 *     TCP
 *     UDP
 *     QUIC
 *     MQTT
 *     gRPC
 *     MPI
 *     RDMA
 *     InfiniBand
 *     vendor transports
 *     cloud providers
 *     hardware vendors
 *     network devices
 *
 * Such concepts remain ordinary names and expressions where appropriate.
 *
 * Example:
 *
 *     protocol: network::request_response;
 *
 *     protocol: vendor::future_transport;
 *
 *     transport: selected_transport;
 *
 * Semantic analysis determines whether a referenced protocol, transport,
 * capability, or policy is valid and realizable.
 *
 * ============================================================================
 * REQUIREMENT / CONSTRAINT / PREFERENCE / CAPABILITY
 * ============================================================================
 *
 * Response properties are syntactic data.
 *
 * Semantic analysis determines whether a property represents:
 *
 *     - requirement;
 *     - constraint;
 *     - capability;
 *     - preference;
 *     - policy;
 *     - metadata;
 *     - implementation hint;
 *     - request/response relationship;
 *     - response semantics.
 *
 * Examples:
 *
 *     requires: capability("network.reliable");
 *
 *     requires: bandwidth >= required_bandwidth;
 *
 *     prefers: locality::near;
 *
 *     constraint: latency < maximum_latency;
 *
 *     capability: capability("network.streaming");
 *
 *     security: security::authenticated;
 *
 * The parser does not determine whether the requirements can be satisfied.
 *
 * ============================================================================
 * SCALABILITY CONTRACT
 * ============================================================================
 *
 * There are NO language-level limits for:
 *
 *     response contracts;
 *     response members;
 *     response properties;
 *     response arguments;
 *     nested response blocks;
 *     qualified-name depth;
 *     response declarations;
 *     request relationships;
 *     message relationships;
 *     endpoints;
 *     channels;
 *     protocols;
 *     services;
 *     nodes;
 *     devices;
 *     network size;
 *     payload size;
 *     bandwidth;
 *     latency;
 *     retries;
 *     distributed participants.
 *
 * Repetition uses ANTLR `*` / `+` constructs.
 *
 * Practical limitations may arise from:
 *
 *     - available memory;
 *     - parser implementation;
 *     - compiler resources;
 *     - operating-system resources;
 *     - runtime resources;
 *     - deployment resources;
 *     - target hardware.
 *
 * Those are implementation/resource limitations, NOT language-level
 * networking limits.
 *
 * ============================================================================
 * "INFINITY" INTERPRETATION
 * ============================================================================
 *
 * "Scale from tiny to infinity" means:
 *
 *     the language grammar does not impose an artificial finite upper bound
 *     on the number, size, or logical complexity of response contracts.
 *
 * It does NOT mean that a physical implementation has infinite resources.
 *
 * Actual execution remains constrained by resources available to the
 * selected compilation/runtime realization.
 *
 * ============================================================================
 * HARD-CODING PROHIBITION
 * ============================================================================
 *
 * This grammar MUST NOT encode:
 *
 *     MAX_RESPONSES
 *     MAX_RESPONSE_PROPERTIES
 *     MAX_RESPONSE_MEMBERS
 *     MAX_REQUESTS
 *     MAX_CHANNELS
 *     MAX_ENDPOINTS
 *     MAX_NODES
 *     MAX_DEVICES
 *     MAX_NETWORK_SIZE
 *     MAX_MESSAGE_SIZE
 *     MAX_PAYLOAD_SIZE
 *     MAX_BANDWIDTH
 *     MAX_LATENCY
 *     MAX_THREADS
 *     MAX_CPUS
 *     MAX_GPUS
 *     MAX_FPGAS
 *     MAX_QPUS
 *     MAX_MEMORY
 *
 * It MUST NOT encode physical resources such as:
 *
 *     cpu_0
 *     gpu_0
 *     fpga_0
 *     qpu_0
 *     node_0
 *     socket_0
 *     interface_0
 *
 * as special networking language concepts.
 *
 * Application source may contain such names as ordinary program data.
 * This grammar assigns them no physical meaning.
 *
 * ============================================================================
 * LEXICAL CONTRACT
 * ============================================================================
 *
 * This grammar defines NO lexer rules.
 *
 * It consumes the canonical:
 *
 *     ZamaniLexer
 *
 * and canonical parser components:
 *
 *     Names
 *     Types
 *     Expressions
 *     Attributes
 *
 * No networking-specific lexer is introduced.
 *
 * The declaration marker is intentionally contextual:
 *
 *     response
 *
 * is represented structurally through:
 *
 *     networkResponseMarker
 *         : identifier
 *         ;
 *
 * Semantic validation establishes whether the marker is the canonical
 * response declaration spelling in the networking declaration context.
 *
 * This preserves the repository's current single lexical-authority model.
 *
 * ============================================================================
 * PARSER DECLARATION
 * ============================================================================
 */

parser grammar NetworkingResponses;

options {
    tokenVocab = ZamaniLexer;
}

import Names, Types, Expressions, Attributes;


/*
 * ============================================================================
 * PUBLIC ENTRY POINT
 * ============================================================================
 *
 * Stable integration boundary for the networking aggregate.
 *
 * Only reusable response declarations are public response constructs.
 *
 * Response invocation/receipt is NOT defined here.
 *
 * Invocation and ordinary expression behavior belong to the canonical
 * expression/call system and to downstream networking semantics.
 * ============================================================================
 */

networkResponseConstruct
    : networkResponseDeclaration
    ;


/*
 * ============================================================================
 * RESPONSE DECLARATION
 * ============================================================================
 *
 * Canonical conceptual forms:
 *
 *     response GetUserResult;
 *
 *     response GetUserResult {
 *         request: api::GetUser;
 *         message: User;
 *         source: user_service;
 *         destination: client;
 *         protocol: network::request_response;
 *     }
 *
 *     response ComputeResult {
 *         request: Compute;
 *         message: ComputeResult;
 *         channel: compute_results;
 *         requires: capability("network.reliable");
 *     };
 *
 * The grammar does not prescribe which properties are mandatory.
 *
 * Completeness and compatibility are semantic responsibilities.
 * ============================================================================
 */

networkResponseDeclaration
    : attribute*
      networkResponseMarker
      identifier
      networkResponseBody?
      SEMICOLON?
    ;


/*
 * ============================================================================
 * CONTEXTUAL RESPONSE MARKER
 * ============================================================================
 *
 * The current canonical lexer does not require a dedicated RESPONSE token
 * for this networking construct.
 *
 * Keeping this as an identifier:
 *
 *     - preserves lexical authority;
 *     - avoids a second keyword registry;
 *     - remains compatible with the current parser hierarchy;
 *     - allows future lexical reservation through the normal compatibility
 *       process without changing the semantic response model.
 * ============================================================================
 */

networkResponseMarker
    : identifier
    ;


/*
 * ============================================================================
 * RESPONSE BODY
 * ============================================================================
 *
 * A response body contains zero or more members.
 *
 * No language-level cardinality limit is imposed.
 * ============================================================================
 */

networkResponseBody
    : LBRACE
      networkResponseMember*
      RBRACE
    ;


/*
 * ============================================================================
 * RESPONSE MEMBER
 * ============================================================================
 *
 * There is deliberately ONE canonical property structure plus a generic
 * nested-block structure.
 *
 * This avoids creating many parser alternatives that all match:
 *
 *     identifier COLON expression SEMI
 *
 * Semantic analysis determines the meaning of the property name.
 * ============================================================================
 */

networkResponseMember
    : attribute*
      networkResponseProperty
    | attribute*
      networkResponseNestedBlock
    ;


/*
 * ============================================================================
 * RESPONSE PROPERTY
 * ============================================================================
 *
 * Canonical form:
 *
 *     key: expression;
 *
 * Examples:
 *
 *     request: api::GetUser;
 *
 *     message: User;
 *
 *     payload: User;
 *
 *     source: user_service;
 *
 *     destination: client;
 *
 *     protocol: network::request_response;
 *
 *     channel: user_results;
 *
 *     status: success;
 *
 *     outcome: accepted;
 *
 *     error: none;
 *
 *     requires: capability("network.reliable");
 *
 *     prefers: locality::near;
 *
 *     constraint: latency < maximum_latency;
 *
 * Qualified property names provide open-world extension:
 *
 *     network::timeout: timeout_value;
 *
 *     vendor::feature: feature_value;
 *
 *     application::metadata: metadata_value;
 * ============================================================================
 */

networkResponseProperty
    : networkResponsePropertyName
      COLON
      networkResponsePropertyValue
      SEMICOLON
    ;


/*
 * ============================================================================
 * RESPONSE PROPERTY NAME
 * ============================================================================
 */

networkResponsePropertyName
    : qualifiedName
    ;


/*
 * ============================================================================
 * RESPONSE PROPERTY VALUE
 * ============================================================================
 *
 * Values use the canonical expression grammar.
 *
 * Networking responses therefore do not create a second:
 *
 *     - literal grammar;
 *     - arithmetic grammar;
 *     - boolean grammar;
 *     - collection grammar;
 *     - call grammar;
 *     - comparison grammar.
 * ============================================================================
 */

networkResponsePropertyValue
    : expression
    ;


/*
 * ============================================================================
 * RESPONSE NESTED BLOCK
 * ============================================================================
 *
 * Nested blocks support structured response configuration without creating
 * one new parser grammar for every future networking concept.
 *
 * Example:
 *
 *     response ComputeResult {
 *         error {
 *             retryable: true;
 *             category: transient;
 *         }
 *
 *         security {
 *             policy: security::authenticated;
 *         }
 *     }
 *
 * Semantic analysis decides whether a nested block is legal.
 * ============================================================================
 */

networkResponseNestedBlock
    : networkResponseNestedBlockName
      LBRACE
      networkResponseNestedMember*
      RBRACE
      SEMICOLON?
    ;


networkResponseNestedBlockName
    : qualifiedName
    ;


networkResponseNestedMember
    : attribute*
      networkResponseProperty
    | attribute*
      networkResponseNestedBlock
    ;


/*
 * ============================================================================
 * STANDARD SEMANTIC PROPERTY CATEGORIES
 * ============================================================================
 *
 * These names are documented semantic vocabulary.
 *
 * They are NOT lexer keywords and are NOT closed parser alternatives.
 *
 * Common response properties include:
 *
 *     request
 *     message
 *     payload
 *     source
 *     destination
 *     channel
 *     protocol
 *     direction
 *     status
 *     outcome
 *     error
 *     errors
 *     metadata
 *     headers
 *     body
 *     result
 *     requires
 *     constraint
 *     constraints
 *     prefers
 *     preference
 *     capability
 *     capabilities
 *     security
 *     policy
 *     reliability
 *     delivery
 *     ordering
 *     latency
 *     availability
 *     durability
 *     priority
 *     deadline
 *     timeout
 *
 * Semantic specifications may standardize these names without making them
 * parser keywords.
 *
 * Future names remain possible without modifying this grammar.
 * ============================================================================
 */


/*
 * ============================================================================
 * REQUEST REFERENCE
 * ============================================================================
 *
 * A response can identify the request contract it answers.
 *
 * Example:
 *
 *     request: api::GetUser;
 *
 * This rule performs no lookup.
 *
 * Semantic analysis determines whether the name denotes a reusable request
 * contract.
 * ============================================================================
 */

networkResponseRequestReference
    : qualifiedName
    ;


/*
 * ============================================================================
 * MESSAGE REFERENCE
 * ============================================================================
 *
 * Message declarations remain owned by:
 *
 *     grammar/networking/messages.g4
 *
 * Data schemas remain owned by:
 *
 *     grammar/data/
 *
 * This grammar only provides the syntactic reference boundary.
 * ============================================================================
 */

networkResponseMessageReference
    : qualifiedName
    ;


/*
 * ============================================================================
 * CHANNEL REFERENCE
 * ============================================================================
 *
 * Channel declarations remain owned by:
 *
 *     grammar/networking/channels.g4
 *
 * This grammar only references them.
 * ============================================================================
 */

networkResponseChannelReference
    : qualifiedName
    ;


/*
 * ============================================================================
 * PROTOCOL REFERENCE
 * ============================================================================
 *
 * Protocol declarations remain owned by:
 *
 *     grammar/networking/protocols.g4
 *
 * This grammar only references them.
 * ============================================================================
 */

networkResponseProtocolReference
    : qualifiedName
    ;


/*
 * ============================================================================
 * RESPONSE REFERENCE
 * ============================================================================
 *
 * Reusable response references are intentionally separate from response
 * declarations.
 *
 * Example:
 *
 *     response: api::GetUserResult;
 *
 * This rule does not resolve the symbol.
 * ============================================================================
 */

networkResponseReference
    : qualifiedName
    ;


/*
 * ============================================================================
 * RESPONSE REFERENCE LIST
 * ============================================================================
 *
 * No finite language-level number of response references is imposed.
 * ============================================================================
 */

networkResponseReferenceList
    : networkResponseReference
      (COMMA networkResponseReference)*
      COMMA?
    ;


/*
 * ============================================================================
 * OPTIONAL RESPONSE REFERENCE LIST
 * ============================================================================
 */

optionalNetworkResponseReferenceList
    : networkResponseReferenceList?
    ;


/*
 * ============================================================================
 * RESPONSE DECLARATION LIST
 * ============================================================================
 */

networkResponseDeclarationList
    : networkResponseDeclaration*
    ;


/*
 * ============================================================================
 * RESPONSE PROPERTY LIST
 * ============================================================================
 */

networkResponsePropertyList
    : networkResponseProperty*
    ;


/*
 * ============================================================================
 * RESPONSE ITEM
 * ============================================================================
 *
 * A response item can be either:
 *
 *     - a reusable response declaration;
 *     - a reference to an already declared response.
 *
 * This rule is intentionally not the networking-domain root.
 * ============================================================================
 */

networkResponseItem
    : networkResponseDeclaration
    | networkResponseReference
    ;


/*
 * ============================================================================
 * RESPONSE EXPRESSION
 * ============================================================================
 *
 * This wrapper provides a stable networking-domain boundary while reusing
 * canonical name syntax.
 *
 * It does not create a second expression language.
 * ============================================================================
 */

networkResponseExpression
    : networkResponseReference
    ;


/*
 * ============================================================================
 * RESPONSE TYPE ANNOTATION
 * ============================================================================
 *
 * A response may carry a semantic type annotation as a property-shaped
 * construct.
 *
 * Example:
 *
 *     payload_type: Result<User>;
 *
 * The type itself belongs to the canonical type grammar.
 *
 * This rule is reusable by downstream grammar components when they require a
 * syntactically explicit response type annotation.
 * ============================================================================
 */

networkResponseTypeAnnotation
    : networkResponsePropertyName
      COLON
      typeExpression
      SEMICOLON
    ;


/*
 * ============================================================================
 * RESPONSE RELATIONSHIP HELPERS
 * ============================================================================
 *
 * These are syntactic helpers only.
 * ============================================================================
 */

networkResponseRequestName
    : qualifiedName
    ;


networkResponseMessageName
    : qualifiedName
    ;


networkResponseChannelName
    : qualifiedName
    ;


networkResponseProtocolName
    : qualifiedName
    ;
