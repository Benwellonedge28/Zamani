# DANGA — Master architecture and engineering design specification

**Location:** `Zamani/crates/danga/docs/DANGA-MASTER-DESIGN.md`  
**Status:** Proposed normative baseline, revision 0.1  
**Implementation:** Safe Rust; independent Cargo workspace member  
**Scope:** Zamani software lifecycle infrastructure

## 1. Purpose and normative language

Danga manages projects, dependencies, builds, execution, verification, distribution, deployment, maintenance and preservation. It orchestrates Zamani rather than duplicating compiler semantics. MUST denotes a mandatory requirement, SHOULD a default with documented exceptions, MAY an optional capability. This master design establishes subsystem contracts; individual file specifications and protocol schemas must be ratified before implementation. No feature described here is asserted to exist today.

## 2. Constitution

Danga MUST operate without mandatory network access, telemetry, AI, centralized registry or remote authorization for locally trusted artifacts. It MUST NOT implement a remote kill switch, silently substitute dependencies, weaken policies, or execute untrusted package scripts by default. Danga-owned Rust targets MUST forbid unsafe code; dependencies require independent safety and supply-chain review. Users own their data, trust roots, caches and infrastructure. Operational limits MUST be explicit, configurable and resource-aware; representational and protocol bounds MUST be documented and versioned. No unlimited allocation or unbounded recursion is implied. Every persistent format MUST be versioned. All external effects require scoped authorization. Determinism is required where the declared toolchain and inputs permit it; nondeterministic results must be labeled. POCO-REAF is an architectural objective, not a guarantee that arbitrary binaries execute on incompatible hardware.

## 3. Repository and crate strategy

Start with one crate, library plus CLI binary. Extract crates only when independent reuse, isolation or compilation boundaries justify it. Preserve existing root workspace settings; inspect root Cargo.toml and AGENTS.md before integration. Use `cargo check -p danga`, `cargo test -p danga`, and `cargo run -p danga -- --help`. Proposed dependency direction: CLI/API → application orchestration → domain services → ports; infrastructure adapters implement ports. Domain services must not import CLI, network clients or concrete storage engines. Compiler integration uses a versioned adapter; compiler never depends on Danga. No nested Cargo workspace is required.

## 4. Execution and data architecture

Request → parse → normalize → discover workspace → load configuration → evaluate trust/policy → resolve dependencies → negotiate capabilities → construct immutable plan → authorize effects → reserve resources → execute DAG → verify outputs → commit transaction → emit report and provenance. Dry-run stops before effects; network discovery itself is an effect. Each stage returns typed errors and diagnostics. Cancellation propagates through all child tasks; partial results are not published as successful artifacts.

Canonical records: ProjectId, PackageId (namespace/name/version/source/digest), TargetId, ToolchainId, ArtifactId, TaskId, PlanId, RunId, PolicyDecisionId, TransactionId and SchemaVersion. IDs must have explicit scope and canonical encoding; content identities include algorithm identifiers. Paths are normalized relative to a declared root; reject traversal and unsafe symlink escapes. Use checked arithmetic and explicit units for time, bytes and resource counts. Stable ordering is independent of hash-map iteration. Distinguish absent, unknown, unsupported and denied values.

## 5. Configuration and manifests

`Zamani.toml` owns package identity, source entry points, language features and dependency declarations. `Danga.toml` owns workspace orchestration, tasks, profiles and targets. Optional `Danga.policy.toml`, `Danga.contract.toml`, `Danga.trust.toml`, `Danga.deploy.toml` and `Danga.reproduce.toml` separate specialized concerns; optional includes must have explicit ownership and cycle detection. `Danga.lock` records exact resolved graph, sources, digests, features and resolver/schema versions. A simple project needs only its package manifest. Precedence: built-in defaults < user configuration < workspace < project < explicit invocation, subject to non-overridable organizational and local trust constraints. Secrets never enter manifests, lockfiles or cache keys in plaintext. Unknown required fields fail; optional extensions are preserved when safe. Schema migrations are transactional, previewable and reversible where feasible.

Illustrative manifest (syntax proposed, not implemented):

```toml
schema = 1
[package]
name = "example"
version = "0.1.0"
[dependencies]
math = { version = "^1.0", registry = "local" }
```

## 6. Package resolution and distribution

Resolve a graph of package identities, features, target predicates and capability constraints using deterministic candidate ordering and backtracking or an equivalent solver. Version semantics are declared per ecosystem. Explain unsatisfiable constraints with dependency paths. Locked mode never changes the graph; offline mode never accesses the network; frozen combines both. Updates require explicit scope and report differences. Registry metadata and packages are verified against configured trust roots and digests; signatures alone do not establish safety. Support local directories, immutable archives, mirrors, federated registries and external adapters. Reject archive traversal, decompression bombs and ambiguous identities. Publishing stages immutable content, verifies authorization, commits metadata and returns a receipt; retries are idempotent. Revocation and yanking inform future policy decisions without deleting local artifacts. Offline trust freshness is reported, never fabricated.

## 7. Build, cache and execution

Construct a typed DAG of declared inputs, outputs, dependencies, tools and effects. Detect cycles before execution. Schedule ready tasks using negotiated CPU, memory, storage, accelerator and worker capacity. Build keys include canonical source digests, dependency graph, compiler identity, target, flags, relevant environment and policy-sensitive inputs. Function-level caching is enabled only with compiler-provided dependency and invalidation contracts; otherwise use compilation-unit caching. Cache hits require integrity verification and compatible trust provenance. Use atomic writes, leases and reachability-based garbage collection. Untrusted cache entries are quarantined. Remote execution uses authenticated workers, capability negotiation, scoped credentials, isolated execution, verified outputs and explicit data-export policy. Never assume a remote worker is trustworthy merely because it is registered.

## 8. Target and compiler integration

Compiler adapter exposes discovery, version negotiation, capabilities, compilation request, diagnostics, artifact manifest and cancellation. Target descriptors are extensible and versioned: architecture, ABI, OS, runtime, features, resource requirements and domain-specific capabilities. Classical, quantum, hybrid, GPU, FPGA, embedded, AI and distributed targets are adapters, not closed architectural enums. Quantum execution requires backend capability, calibration and authorization checks; stochastic outcomes use statistical acceptance rather than bitwise reproducibility. HDL synthesis and deployment are delegated to appropriate tools. Danga does not own ZUIR semantics, optimization passes, quantum scheduling or hardware control. Unsupported target requests fail with actionable diagnostics. Portable artifacts require compatible runtime or recompilation; native artifacts are not universally portable.

## 9. Security and threat model

Threats include malicious packages, compromised registries/workers, dependency confusion, cache poisoning, path traversal, secret leakage, replay, resource exhaustion, compromised plugins and unauthorized deployment. Controls: explicit source pinning, signed metadata, content verification, scoped capabilities, sandboxing, least privilege, isolated credentials, authenticated transport, replay protection, quotas and audit evidence. Sandbox enforcement uses platform adapters and must fail closed when required isolation is unavailable. No shell interpolation of untrusted strings. Secrets use OS or configured vault adapters and short-lived handles. Redact logs and diagnostics. Cryptographic algorithms are negotiated from approved policy, not invented. Plugins run out of process or in a suitable sandbox with versioned interfaces and explicit permissions. AI output is untrusted advice; proposed edits and commands require normal authorization. No AI may bypass policy.

## 10. State, transactions and recovery

Separate project state, user configuration, content store, transient execution state and secrets. Storage ports support atomic compare-and-swap, transactions, leases and durable journals; concrete backend choice is replaceable. Transaction states: prepared, executing, verifying, committed, aborted, recovery-required. Journal intent before external effects. Local commits use atomic replacement where supported; remote operations use idempotency keys and compensating actions where possible. Never promise rollback of irreversible external effects. On restart, reconcile journal and external receipts. Preserve user modifications and require approval for destructive recovery. Concurrent operations use scoped locks and fencing tokens; stale leases cannot commit.

## 11. Interfaces and command contract

CLI commands share typed request/result structures with library API. Structured output has versioned schema; stdout is reserved for requested data and stderr for diagnostics. Stable exit classes distinguish success, invalid input, policy denial, resolution failure, execution failure, cancellation and internal failure; exact numeric mapping is a protocol specification deliverable. Commands support applicable `--offline`, `--locked`, `--frozen`, `--dry-run`, `--format`, `--target`, `--profile` and resource options. Unsupported combinations fail explicitly. RPC, worker, registry, IDE, MCP and ABI adapters use negotiated versions, authentication where applicable, bounded messages and cancellation. No protocol may bypass application policy.

| Command family | Operations |
|---|---|
| Project | new, init, clone, info, template |
| Build | build, run, check, watch, clean, graph, profile |
| Dependencies | add, remove, update, resolve, tree, vendor |
| Quality | test, bench, lint, fmt, verify, prove, doc |
| Trust | audit, scan, sign, trust, attest, compliance, certify |
| Distribution | package, publish, install, uninstall, mirror, registry |
| Release | release, version, changelog, deploy, rollback, promote |
| Infrastructure | worker, cluster, daemon, env, shell, toolchain, target |
| Intelligence | doctor, diagnose, suggest, repair, memory |
| Preservation | archive, restore, reproduce, snapshot, migrate, recover |
| Governance | policy, contract, plugin, extension, hook, cache, gc, simulate |

## 12. Subsystem ownership and directory specification

The following tree is a planned implementation inventory, not a claim about existing files. Each listed leaf module is a distinct responsibility. Every module directory has a `mod.rs` unless represented by a single file. Tests may be colocated plus integration suites. Do not create empty placeholder implementations merely to match the tree.

```text
Zamani/
  Cargo.toml
  Cargo.lock
  crates/
    danga/
      Cargo.toml
      AGENTS.md
      README.md
      CHANGELOG.md
      SECURITY.md
      src/
        lib.rs
        main.rs
        core/
          mod.rs
          identity/
            mod.rs
            project.rs
            package.rs
            artifact.rs
            task.rs
            run.rs
            target.rs
            toolchain.rs
            transaction.rs
          model/
            mod.rs
            version.rs
            digest.rs
            timestamp.rs
            units.rs
            capability.rs
            metadata.rs
          error/
            mod.rs
            kind.rs
            context.rs
            diagnostic.rs
            result.rs
          validation/
            mod.rs
            invariant.rs
            canonicalization.rs
        config/
          mod.rs
          source/
            mod.rs
            defaults.rs
            user.rs
            workspace.rs
            project.rs
            environment.rs
            invocation.rs
          merge/
            mod.rs
            precedence.rs
            provenance.rs
            conflict.rs
          schema/
            mod.rs
            version.rs
            validation.rs
            migration.rs
        manifest/
          mod.rs
          model/
            mod.rs
            package.rs
            workspace.rs
            dependency.rs
            feature.rs
            profile.rs
            task.rs
            target.rs
          codec/
            mod.rs
            parse.rs
            emit.rs
            preserve.rs
          validation/
            mod.rs
            semantic.rs
            include.rs
            cycle.rs
        workspace/
          mod.rs
          discovery/
            mod.rs
            root.rs
            members.rs
            boundaries.rs
          graph/
            mod.rs
            membership.rs
            dependency.rs
            ordering.rs
          operations/
            mod.rs
            init.rs
            inspect.rs
            selection.rs
        package/
          mod.rs
          model/
            mod.rs
            identity.rs
            metadata.rs
            source.rs
            archive.rs
          lifecycle/
            mod.rs
            create.rs
            pack.rs
            unpack.rs
            install.rs
            uninstall.rs
          sources/
            mod.rs
            local.rs
            registry.rs
            git.rs
            external.rs
        resolver/
          mod.rs
          model/
            mod.rs
            constraint.rs
            candidate.rs
            graph.rs
            solution.rs
          solver/
            mod.rs
            search.rs
            propagation.rs
            backtrack.rs
            ordering.rs
          features/
            mod.rs
            unification.rs
            predicates.rs
          explain/
            mod.rs
            conflict.rs
            path.rs
            report.rs
        lockfile/
          mod.rs
          model/
            mod.rs
            header.rs
            entry.rs
            graph.rs
            integrity.rs
          codec/
            mod.rs
            read.rs
            write.rs
            canonical.rs
          operations/
            mod.rs
            verify.rs
            diff.rs
            update.rs
            migrate.rs
        build/
          mod.rs
          graph/
            mod.rs
            node.rs
            edge.rs
            dag.rs
            cycle.rs
          planning/
            mod.rs
            inputs.rs
            outputs.rs
            fingerprint.rs
            plan.rs
          execution/
            mod.rs
            dispatch.rs
            incremental.rs
            invalidation.rs
          report/
            mod.rs
            status.rs
            metrics.rs
            summary.rs
        compiler/
          mod.rs
          ports/
            mod.rs
            adapter.rs
            request.rs
            response.rs
            capabilities.rs
          adapters/
            mod.rs
            zamani.rs
            external.rs
          integration/
            mod.rs
            diagnostics.rs
            artifact.rs
            cancellation.rs
        toolchain/
          mod.rs
          model/
            mod.rs
            descriptor.rs
            version.rs
            component.rs
          operations/
            mod.rs
            discover.rs
            install.rs
            select.rs
            verify.rs
            remove.rs
          sources/
            mod.rs
            local.rs
            registry.rs
            mirror.rs
        target/
          mod.rs
          model/
            mod.rs
            descriptor.rs
            requirements.rs
            compatibility.rs
          domains/
            mod.rs
            classical.rs
            quantum.rs
            hybrid.rs
            embedded.rs
            accelerator.rs
            hdl.rs
            ai.rs
            distributed.rs
          selection/
            mod.rs
            discover.rs
            negotiate.rs
            validate.rs
        cache/
          mod.rs
          keys/
            mod.rs
            canonical.rs
            fingerprint.rs
            dependency.rs
          store/
            mod.rs
            lookup.rs
            insert.rs
            quarantine.rs
          maintenance/
            mod.rs
            lease.rs
            eviction.rs
            gc.rs
          granularity/
            mod.rs
            artifact.rs
            unit.rs
            function.rs
        artifact/
          mod.rs
          model/
            mod.rs
            descriptor.rs
            manifest.rs
            digest.rs
          operations/
            mod.rs
            stage.rs
            verify.rs
            commit.rs
            export.rs
          formats/
            mod.rs
            native.rs
            portable.rs
            archive.rs
            evidence.rs
        storage/
          mod.rs
          ports/
            mod.rs
            blob.rs
            metadata.rs
            transaction.rs
            lock.rs
          backends/
            mod.rs
            filesystem.rs
            embedded.rs
            remote.rs
          maintenance/
            mod.rs
            integrity.rs
            migration.rs
            backup.rs
        registry/
          mod.rs
          model/
            mod.rs
            namespace.rs
            index.rs
            metadata.rs
            receipt.rs
          client/
            mod.rs
            discover.rs
            fetch.rs
            publish.rs
            yank.rs
          server/
            mod.rs
            service.rs
            authorization.rs
            index.rs
          federation/
            mod.rs
            mirror.rs
            replication.rs
            conflict.rs
            trust.rs
        network/
          mod.rs
          transport/
            mod.rs
            client.rs
            server.rs
            tls.rs
          protocol/
            mod.rs
            handshake.rs
            framing.rs
            retry.rs
          offline/
            mod.rs
            guard.rs
            queue.rs
            sync.rs
        distributed/
          mod.rs
          worker/
            mod.rs
            identity.rs
            capability.rs
            heartbeat.rs
            executor.rs
          coordinator/
            mod.rs
            registration.rs
            lease.rs
            dispatch.rs
          scheduler/
            mod.rs
            placement.rs
            fairness.rs
            locality.rs
          verification/
            mod.rs
            receipt.rs
            output.rs
            attestation.rs
        execution/
          mod.rs
          model/
            mod.rs
            request.rs
            plan.rs
            outcome.rs
            effect.rs
          local/
            mod.rs
            process.rs
            environment.rs
            cancellation.rs
          scheduler/
            mod.rs
            ready_queue.rs
            priority.rs
            reservation.rs
          remote/
            mod.rs
            dispatch.rs
            reconcile.rs
        sandbox/
          mod.rs
          model/
            mod.rs
            permission.rs
            isolation.rs
            requirement.rs
          platform/
            mod.rs
            linux.rs
            windows.rs
            macos.rs
            portable.rs
          enforcement/
            mod.rs
            filesystem.rs
            network.rs
            process.rs
            resource.rs
        security/
          mod.rs
          trust/
            mod.rs
            root.rs
            delegation.rs
            revocation.rs
            freshness.rs
          crypto/
            mod.rs
            digest.rs
            signature.rs
            verification.rs
          secrets/
            mod.rs
            handle.rs
            provider.rs
            redaction.rs
          audit/
            mod.rs
            vulnerability.rs
            dependency.rs
            license.rs
        policy/
          mod.rs
          model/
            mod.rs
            rule.rs
            decision.rs
            evidence.rs
          engine/
            mod.rs
            evaluate.rs
            combine.rs
            explain.rs
          sources/
            mod.rs
            local.rs
            organization.rs
            project.rs
        contract/
          mod.rs
          model/
            mod.rs
            precondition.rs
            postcondition.rs
            invariant.rs
          engine/
            mod.rs
            evaluate.rs
            enforce.rs
            report.rs
          integration/
            mod.rs
            build.rs
            test.rs
            release.rs
        task/
          mod.rs
          model/
            mod.rs
            definition.rs
            dependency.rs
            parameter.rs
          engine/
            mod.rs
            plan.rs
            execute.rs
            watch.rs
          hooks/
            mod.rs
            registration.rs
            dispatch.rs
            authorization.rs
        testing/
          mod.rs
          model/
            mod.rs
            suite.rs
            case.rs
            outcome.rs
          runners/
            mod.rs
            unit.rs
            integration.rs
            property.rs
            fuzz.rs
            distributed.rs
            quantum.rs
          report/
            mod.rs
            aggregate.rs
            junit.rs
            structured.rs
        benchmark/
          mod.rs
          model/
            mod.rs
            workload.rs
            sample.rs
            metric.rs
          execution/
            mod.rs
            warmup.rs
            measurement.rs
            baseline.rs
          analysis/
            mod.rs
            statistics.rs
            regression.rs
            report.rs
        documentation/
          mod.rs
          generation/
            mod.rs
            api.rs
            project.rs
            reference.rs
          validation/
            mod.rs
            links.rs
            examples.rs
            coverage.rs
          formats/
            mod.rs
            markdown.rs
            html.rs
            structured.rs
        environment/
          mod.rs
          model/
            mod.rs
            descriptor.rs
            variable.rs
            dependency.rs
          operations/
            mod.rs
            resolve.rs
            activate.rs
            snapshot.rs
          adapters/
            mod.rs
            native.rs
            container.rs
            virtual.rs
        deployment/
          mod.rs
          model/
            mod.rs
            destination.rs
            release.rs
            strategy.rs
          planning/
            mod.rs
            diff.rs
            preview.rs
            authorization.rs
          execution/
            mod.rs
            apply.rs
            promote.rs
            rollback.rs
            reconcile.rs
          adapters/
            mod.rs
            local.rs
            cloud.rs
            edge.rs
            embedded.rs
        release/
          mod.rs
          model/
            mod.rs
            version.rs
            changelog.rs
            channel.rs
          operations/
            mod.rs
            prepare.rs
            verify.rs
            publish.rs
            promote.rs
        provenance/
          mod.rs
          model/
            mod.rs
            statement.rs
            material.rs
            subject.rs
          attestation/
            mod.rs
            generate.rs
            sign.rs
            verify.rs
          export/
            mod.rs
            bundle.rs
            formats.rs
        reproducibility/
          mod.rs
          model/
            mod.rs
            recipe.rs
            input.rs
            evidence.rs
          verification/
            mod.rs
            rebuild.rs
            compare.rs
            classify.rs
          environment/
            mod.rs
            capture.rs
            normalize.rs
            restore.rs
        preservation/
          mod.rs
          archive/
            mod.rs
            manifest.rs
            bundle.rs
            export.rs
            import.rs
          reconstruction/
            mod.rs
            discover.rs
            restore.rs
            verify.rs
          retention/
            mod.rs
            policy.rs
            migration.rs
            integrity.rs
        migration/
          mod.rs
          model/
            mod.rs
            plan.rs
            step.rs
            compatibility.rs
          engine/
            mod.rs
            preview.rs
            apply.rs
            rollback.rs
          adapters/
            mod.rs
            manifest.rs
            lockfile.rs
            storage.rs
            toolchain.rs
        memory/
          mod.rs
          model/
            mod.rs
            decision.rs
            event.rs
            reference.rs
          store/
            mod.rs
            append.rs
            query.rs
            export.rs
          privacy/
            mod.rs
            retention.rs
            consent.rs
            redaction.rs
        intelligence/
          mod.rs
          ports/
            mod.rs
            provider.rs
            request.rs
            response.rs
          diagnosis/
            mod.rs
            collect.rs
            analyze.rs
            explain.rs
          repair/
            mod.rs
            proposal.rs
            preview.rs
            authorization.rs
          providers/
            mod.rs
            local.rs
            remote.rs
            disabled.rs
        diagnostics/
          mod.rs
          model/
            mod.rs
            severity.rs
            span.rs
            code.rs
            suggestion.rs
          render/
            mod.rs
            human.rs
            json.rs
            machine.rs
          doctor/
            mod.rs
            checks.rs
            report.rs
            remediation.rs
        resource/
          mod.rs
          model/
            mod.rs
            capacity.rs
            demand.rs
            budget.rs
            units.rs
          discovery/
            mod.rs
            host.rs
            worker.rs
            target.rs
          management/
            mod.rs
            reserve.rs
            release.rs
            negotiate.rs
            account.rs
        extension/
          mod.rs
          model/
            mod.rs
            descriptor.rs
            capability.rs
            version.rs
          runtime/
            mod.rs
            load.rs
            isolate.rs
            invoke.rs
            unload.rs
          registry/
            mod.rs
            discover.rs
            verify.rs
            authorize.rs
        protocol/
          mod.rs
          common/
            mod.rs
            version.rs
            envelope.rs
            error.rs
            handshake.rs
          registry/
            mod.rs
            request.rs
            response.rs
          worker/
            mod.rs
            request.rs
            response.rs
          rpc/
            mod.rs
            request.rs
            response.rs
          events/
            mod.rs
            envelope.rs
            subscription.rs
        api/
          mod.rs
          application/
            mod.rs
            request.rs
            response.rs
            service.rs
          adapters/
            mod.rs
            library.rs
            rpc.rs
            ide.rs
            mcp.rs
            abi.rs
        cli/
          mod.rs
          parse/
            mod.rs
            arguments.rs
            flags.rs
            commands.rs
          dispatch/
            mod.rs
            routing.rs
            context.rs
          output/
            mod.rs
            human.rs
            structured.rs
            exit.rs
        transaction/
          mod.rs
          model/
            mod.rs
            intent.rs
            state.rs
            receipt.rs
          journal/
            mod.rs
            append.rs
            replay.rs
            checkpoint.rs
          engine/
            mod.rs
            prepare.rs
            commit.rs
            abort.rs
            reconcile.rs
        recovery/
          mod.rs
          detection/
            mod.rs
            interrupted.rs
            corrupt.rs
            inconsistent.rs
          planning/
            mod.rs
            strategy.rs
            impact.rs
            authorization.rs
          execution/
            mod.rs
            resume.rs
            repair.rs
            quarantine.rs
        observability/
          mod.rs
          events/
            mod.rs
            event.rs
            sink.rs
            filter.rs
          metrics/
            mod.rs
            counter.rs
            histogram.rs
            gauge.rs
          tracing/
            mod.rs
            span.rs
            context.rs
            redaction.rs
        compatibility/
          mod.rs
          model/
            mod.rs
            api.rs
            abi.rs
            behavior.rs
            schema.rs
          analysis/
            mod.rs
            diff.rs
            classify.rs
            report.rs
        compliance/
          mod.rs
          model/
            mod.rs
            requirement.rs
            control.rs
            evidence.rs
          verification/
            mod.rs
            evaluate.rs
            gap.rs
            report.rs
          certification/
            mod.rs
            bundle.rs
            traceability.rs
        interoperability/
          mod.rs
          ports/
            mod.rs
            ecosystem.rs
            adapter.rs
          adapters/
            mod.rs
            cargo.rs
            npm.rs
            pypi.rs
            maven.rs
            gradle.rs
            cmake.rs
            meson.rs
            bazel.rs
            oci.rs
          translation/
            mod.rs
            identity.rs
            constraints.rs
            artifacts.rs
        simulation/
          mod.rs
          model/
            mod.rs
            scenario.rs
            assumption.rs
            outcome.rs
          engine/
            mod.rs
            plan.rs
            estimate.rs
            compare.rs
        template/
          mod.rs
          model/
            mod.rs
            descriptor.rs
            parameter.rs
          operations/
            mod.rs
            discover.rs
            render.rs
            validate.rs
        governance/
          mod.rs
          model/
            mod.rs
            role.rs
            permission.rs
            approval.rs
          engine/
            mod.rs
            authorize.rs
            delegate.rs
            revoke.rs
        daemon/
          mod.rs
          service/
            mod.rs
            lifecycle.rs
            session.rs
            shutdown.rs
          ipc/
            mod.rs
            endpoint.rs
            authentication.rs
            dispatch.rs
        verification/
          mod.rs
          model/
            mod.rs
            claim.rs
            evidence.rs
            verdict.rs
          engine/
            mod.rs
            integrity.rs
            semantic.rs
            acceptance.rs
          adapters/
            mod.rs
            proof.rs
            external.rs
            statistical.rs
        application/
          mod.rs
          use_cases/
            mod.rs
            project.rs
            dependency.rs
            build.rs
            test.rs
            publish.rs
            deploy.rs
            archive.rs
            recover.rs
          context/
            mod.rs
            services.rs
            authorization.rs
            cancellation.rs
          orchestration/
            mod.rs
            pipeline.rs
            transaction.rs
            report.rs
      docs/
        DANGA-MASTER-DESIGN.md
        constitution.md
        architecture.md
        roadmap.md
        decisions/
        specifications/
          core/
            README.md
          config/
            README.md
          manifest/
            README.md
          workspace/
            README.md
          package/
            README.md
          resolver/
            README.md
          lockfile/
            README.md
          build/
            README.md
          compiler/
            README.md
          toolchain/
            README.md
          target/
            README.md
          cache/
            README.md
          artifact/
            README.md
          storage/
            README.md
          registry/
            README.md
          network/
            README.md
          distributed/
            README.md
          execution/
            README.md
          sandbox/
            README.md
          security/
            README.md
          policy/
            README.md
          contract/
            README.md
          task/
            README.md
          testing/
            README.md
          benchmark/
            README.md
          documentation/
            README.md
          environment/
            README.md
          deployment/
            README.md
          release/
            README.md
          provenance/
            README.md
          reproducibility/
            README.md
          preservation/
            README.md
          migration/
            README.md
          memory/
            README.md
          intelligence/
            README.md
          diagnostics/
            README.md
          resource/
            README.md
          extension/
            README.md
          protocol/
            README.md
          api/
            README.md
          cli/
            README.md
          transaction/
            README.md
          recovery/
            README.md
          observability/
            README.md
          compatibility/
            README.md
          compliance/
            README.md
          interoperability/
            README.md
          simulation/
            README.md
          template/
            README.md
          governance/
            README.md
          daemon/
            README.md
          verification/
            README.md
          application/
            README.md
      schemas/
        manifest/
        lockfile/
        policy/
        protocol/
        provenance/
      tests/
        integration/
        conformance/
        security/
        recovery/
        fixtures/
      benches/
      examples/
      fuzz/
      scripts/
```

### Module responsibility register

Each row defines the owned concerns; cross-module access is through public contracts, not private storage.

| Module | Owned concerns |
|---|---|
| `core` | identity: project, package, artifact, task, run, target, toolchain, transaction; model: version, digest, timestamp, units, capability, metadata; error: kind, context, diagnostic, result; validation: invariant, canonicalization |
| `config` | source: defaults, user, workspace, project, environment, invocation; merge: precedence, provenance, conflict; schema: version, validation, migration |
| `manifest` | model: package, workspace, dependency, feature, profile, task, target; codec: parse, emit, preserve; validation: semantic, include, cycle |
| `workspace` | discovery: root, members, boundaries; graph: membership, dependency, ordering; operations: init, inspect, selection |
| `package` | model: identity, metadata, source, archive; lifecycle: create, pack, unpack, install, uninstall; sources: local, registry, git, external |
| `resolver` | model: constraint, candidate, graph, solution; solver: search, propagation, backtrack, ordering; features: unification, predicates; explain: conflict, path, report |
| `lockfile` | model: header, entry, graph, integrity; codec: read, write, canonical; operations: verify, diff, update, migrate |
| `build` | graph: node, edge, dag, cycle; planning: inputs, outputs, fingerprint, plan; execution: dispatch, incremental, invalidation; report: status, metrics, summary |
| `compiler` | ports: adapter, request, response, capabilities; adapters: zamani, external; integration: diagnostics, artifact, cancellation |
| `toolchain` | model: descriptor, version, component; operations: discover, install, select, verify, remove; sources: local, registry, mirror |
| `target` | model: descriptor, requirements, compatibility; domains: classical, quantum, hybrid, embedded, accelerator, hdl, ai, distributed; selection: discover, negotiate, validate |
| `cache` | keys: canonical, fingerprint, dependency; store: lookup, insert, quarantine; maintenance: lease, eviction, gc; granularity: artifact, unit, function |
| `artifact` | model: descriptor, manifest, digest; operations: stage, verify, commit, export; formats: native, portable, archive, evidence |
| `storage` | ports: blob, metadata, transaction, lock; backends: filesystem, embedded, remote; maintenance: integrity, migration, backup |
| `registry` | model: namespace, index, metadata, receipt; client: discover, fetch, publish, yank; server: service, authorization, index; federation: mirror, replication, conflict, trust |
| `network` | transport: client, server, tls; protocol: handshake, framing, retry; offline: guard, queue, sync |
| `distributed` | worker: identity, capability, heartbeat, executor; coordinator: registration, lease, dispatch; scheduler: placement, fairness, locality; verification: receipt, output, attestation |
| `execution` | model: request, plan, outcome, effect; local: process, environment, cancellation; scheduler: ready_queue, priority, reservation; remote: dispatch, reconcile |
| `sandbox` | model: permission, isolation, requirement; platform: linux, windows, macos, portable; enforcement: filesystem, network, process, resource |
| `security` | trust: root, delegation, revocation, freshness; crypto: digest, signature, verification; secrets: handle, provider, redaction; audit: vulnerability, dependency, license |
| `policy` | model: rule, decision, evidence; engine: evaluate, combine, explain; sources: local, organization, project |
| `contract` | model: precondition, postcondition, invariant; engine: evaluate, enforce, report; integration: build, test, release |
| `task` | model: definition, dependency, parameter; engine: plan, execute, watch; hooks: registration, dispatch, authorization |
| `testing` | model: suite, case, outcome; runners: unit, integration, property, fuzz, distributed, quantum; report: aggregate, junit, structured |
| `benchmark` | model: workload, sample, metric; execution: warmup, measurement, baseline; analysis: statistics, regression, report |
| `documentation` | generation: api, project, reference; validation: links, examples, coverage; formats: markdown, html, structured |
| `environment` | model: descriptor, variable, dependency; operations: resolve, activate, snapshot; adapters: native, container, virtual |
| `deployment` | model: destination, release, strategy; planning: diff, preview, authorization; execution: apply, promote, rollback, reconcile; adapters: local, cloud, edge, embedded |
| `release` | model: version, changelog, channel; operations: prepare, verify, publish, promote |
| `provenance` | model: statement, material, subject; attestation: generate, sign, verify; export: bundle, formats |
| `reproducibility` | model: recipe, input, evidence; verification: rebuild, compare, classify; environment: capture, normalize, restore |
| `preservation` | archive: manifest, bundle, export, import; reconstruction: discover, restore, verify; retention: policy, migration, integrity |
| `migration` | model: plan, step, compatibility; engine: preview, apply, rollback; adapters: manifest, lockfile, storage, toolchain |
| `memory` | model: decision, event, reference; store: append, query, export; privacy: retention, consent, redaction |
| `intelligence` | ports: provider, request, response; diagnosis: collect, analyze, explain; repair: proposal, preview, authorization; providers: local, remote, disabled |
| `diagnostics` | model: severity, span, code, suggestion; render: human, json, machine; doctor: checks, report, remediation |
| `resource` | model: capacity, demand, budget, units; discovery: host, worker, target; management: reserve, release, negotiate, account |
| `extension` | model: descriptor, capability, version; runtime: load, isolate, invoke, unload; registry: discover, verify, authorize |
| `protocol` | common: version, envelope, error, handshake; registry: request, response; worker: request, response; rpc: request, response; events: envelope, subscription |
| `api` | application: request, response, service; adapters: library, rpc, ide, mcp, abi |
| `cli` | parse: arguments, flags, commands; dispatch: routing, context; output: human, structured, exit |
| `transaction` | model: intent, state, receipt; journal: append, replay, checkpoint; engine: prepare, commit, abort, reconcile |
| `recovery` | detection: interrupted, corrupt, inconsistent; planning: strategy, impact, authorization; execution: resume, repair, quarantine |
| `observability` | events: event, sink, filter; metrics: counter, histogram, gauge; tracing: span, context, redaction |
| `compatibility` | model: api, abi, behavior, schema; analysis: diff, classify, report |
| `compliance` | model: requirement, control, evidence; verification: evaluate, gap, report; certification: bundle, traceability |
| `interoperability` | ports: ecosystem, adapter; adapters: cargo, npm, pypi, maven, gradle, cmake, meson, bazel, oci; translation: identity, constraints, artifacts |
| `simulation` | model: scenario, assumption, outcome; engine: plan, estimate, compare |
| `template` | model: descriptor, parameter; operations: discover, render, validate |
| `governance` | model: role, permission, approval; engine: authorize, delegate, revoke |
| `daemon` | service: lifecycle, session, shutdown; ipc: endpoint, authentication, dispatch |
| `verification` | model: claim, evidence, verdict; engine: integrity, semantic, acceptance; adapters: proof, external, statistical |
| `application` | use_cases: project, dependency, build, test, publish, deploy, archive, recover; context: services, authorization, cancellation; orchestration: pipeline, transaction, report |

## 13. Cross-subsystem contracts

| Provider | Consumer | Contract and failure behavior |
|---|---|---|
| Manifest/config | Resolver/build | Validated immutable snapshot; reject ambiguity |
| Resolver | Lockfile/build | Exact graph with source and feature provenance; no partial success |
| Policy/governance | Application/execution | Scoped decision tied to plan digest; deny on missing mandatory evidence |
| Resource | Scheduler | Lease with capacity and expiry; release on cancellation |
| Compiler | Build | Versioned request/result; unsupported capabilities are explicit |
| Sandbox | Execution | Enforced isolation receipt; fail closed if required controls unavailable |
| Cache | Build | Verified compatible artifact or miss; corrupt data quarantined |
| Artifact | Registry/deployment | Immutable manifest and digest; no publication before verification |
| Transaction | All mutations | Durable intent, receipt and reconciliation |
| Provenance | Verification/compliance | Signed or explicitly unsigned evidence with trust status |
| Memory/intelligence | Diagnostics | Advisory output only; no direct privileged execution |
| Preservation | Reproducibility | Complete recipe and materials or explicit missing-input report |

## 14. Quality, contracts and certification

Test runner supports deterministic seeds, isolation, fixtures, retries with visible history, cancellation and structured results. Benchmarks record environment, workload, samples and uncertainty; regressions compare compatible baselines. Contract engine checks preconditions, postconditions and invariants at declared lifecycle boundaries; unknown mandatory results deny progression. Formal proof adapters preserve tool version and assumptions. Certification generates traceable evidence against selected standards; Danga itself cannot confer regulatory certification. License checks distinguish known, unknown and conflicting obligations. Deployment supports previews, staged promotion, health gates and rollback where feasible. Compatibility engine distinguishes source/API, ABI, schema and behavioral changes; no claim of behavioral equivalence without evidence.

## 15. Preservation, observability and intelligence

Archives include source, exact dependency closure, toolchain descriptors and available binaries, build recipes, target descriptors, hashes, licenses and verification evidence. Report unavailable or legally nonredistributable materials. Restore validates schema and integrity before writing; never overwrite user files without authorization. Reproduction classifies bitwise match, semantic/statistical match, mismatch or insufficient evidence. Local observability uses structured events and correlation IDs; export is opt-in and redacted. Project memory records decisions and provenance with configurable retention, export and deletion. AI providers are optional, local or explicitly authorized remote; no automatic source upload. Repair proposals show diffs and expected effects and pass normal policy gates.

## 16. Resource and performance policy

Discover capacity dynamically; budgets may be supplied per invocation, workspace, organization or worker. Effective budget is the intersection of applicable constraints. Unknown capacity requires conservative behavior or explicit authorization. Backpressure, bounded queues, streaming parsing, checked arithmetic and cancellation are mandatory. Limits include graph nodes, depth, archive expansion, message size, concurrency, time, memory, disk and network transfer. Defaults are documented policy, not immutable architecture. Measure cold/warm builds, resolution, cache hit rates, worker utilization, cancellation latency and recovery. Set quantitative service objectives from measured baseline and target deployment profile rather than inventing universal thresholds.

## 17. Testing and release gates

Unit tests cover every public invariant and error class. Property tests cover canonicalization, graph resolution and serialization. Fuzz parsers, archives, protocol frames and manifests. Integration tests cover CLI/library parity, real compiler adapter, local registry and sandbox. Fault injection covers interrupted writes, corrupt cache, worker loss, expired leases and network partition. Security tests cover traversal, malicious hooks, confused deputy, credential redaction and dependency confusion. Conformance fixtures validate schema compatibility and deterministic outputs. Cross-platform CI tests supported platforms and explicitly records unsupported capabilities. Release requires formatting, linting, compilation, tests, dependency audit, license review, signed artifact manifest, migration verification and documented known limitations. Never bypass failed gates silently.

## 18. Implementation sequence and acceptance gates

| Phase | Scope | Exit evidence |
|---|---|---|
| 0 | Repository inspection, constitution, ADRs, file specifications | Workspace integration approved; contracts reviewed |
| 1 | Core, diagnostics, config, resource, storage ports | Canonical IDs, typed errors, limits and serialization tests |
| 2 | Manifest, workspace, package, lockfile, resolver | Offline deterministic resolution and conflict explanations |
| 3 | Compiler, target, toolchain, build, execution | Real Zamani build through adapter; cancellation and graph tests |
| 4 | Cache, artifact, transaction, recovery | Verified incremental builds and crash recovery |
| 5 | Sandbox, security, policy, governance | Malicious fixtures denied; no unauthorized effects |
| 6 | Task, testing, benchmark, documentation | Dependency-aware task execution and structured reports |
| 7 | Registry, network, release, provenance | Signed local publish/install and offline mirror |
| 8 | Distributed, protocol, daemon, API | Authenticated workers; partition and lease recovery |
| 9 | Deployment, environment, compatibility, compliance | Preview, authorized promotion and evidence bundles |
| 10 | Preservation, reproducibility, migration | Restore historical fixture and classify reproduction |
| 11 | Extension, interoperability, intelligence, memory | Isolated plugins; optional AI; export and privacy tests |
| 12 | Production hardening and self-hosting evaluation | Independent security review and reproducible release evidence |

Security controls must be introduced before any feature exposes the corresponding risk, regardless of phase numbering. Self-hosting is contingent on Zamani maturity, not a calendar promise.

## 19. Per-file specification template

Before implementing each planned source file, create a corresponding specification under `docs/specifications/<module>/<group>/<file>.md`. It MUST define purpose, owned responsibilities, forbidden responsibilities, imports and dependency direction, public types and signatures, invariants, state transitions, algorithm and complexity, resource accounting, cancellation, concurrency, error mapping, security boundaries, persistence and compatibility, integration call sites, test cases, acceptance criteria and migration implications. Independent foundational files first. Avoid placeholder APIs and undocumented assumptions. Changes to approved contracts require an ADR and impact review.

## 20. Open decisions and blockers

The actual Zamani repository and root workspace configuration were not inspected for this document. The proposed directory tree, module boundaries, command vocabulary, manifest names and implementation phases require review. Exact compiler adapter signatures depend on the existing Zamani compiler API. Cryptographic suite, storage implementation, sandbox mechanisms, registry wire format, supported platform matrix, numerical performance targets and license policy require dedicated ADRs and threat-model review. This master document is not a substitute for those detailed specifications or proof of production readiness. No repository files were changed.
