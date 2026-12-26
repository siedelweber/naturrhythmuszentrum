<!-- SPDX-License-Identifier: CC0-1.0 -->

# nrz-cas · `guide:cas:overview`

## Purpose · `sec:cas:purpose`

`nrz-cas` owns the exact mathematical structure and checked judgments behind the engine's descriptor graph. It keeps symbols, immutable sorts, original expressions, contexts and relations independent of any floating computation. Bindings uses that structure to express physical meanings; matrix executes numerical procedures in a separate graph of region versions and kernel applications. CAS makes exact definitions and proofs reproducible across machines without requiring floating results to have identical bits.

## Place in the engine · `sec:cas:engine`

The dependency direction is matrix → bindings → CAS. CAS depends on no other engine crate; bindings and docgen are its direct workspace clients. It owns exact graph construction, rational and source-free constant algebra, original occurrence coverage, a closed proof kernel, bounded producers and portable expected-judgment replay. Physical kinds, units and representation choices belong to the bindings client; numerical storage, enclosures and kernel execution belong below matrix's numerical boundary.

A descriptor is intended to retain meaning as CAS nodes and checked relations, including axes and representations. The implementation already has scalar sorts, mathematical shape syntax and `SymbolRelation` associations for copy results and deterministic/numerical-error companions. The full graph-backed physical vocabulary belongs to the descriptor-graph step in `docs/design/descriptor-binding.md`. An admitted relation states structure; it is not automatically an equation, a theorem or permission to access a heap.

No heap value enters CAS. Bindings exports a source-free exact constant spelling, scalar encloses it in the requested format, and matrix retains the import error. Exact scale admission follows the “Descriptor unit authority” decision in `docs/design/units-design.md`. Exact π, e and supported root expressions can be valid definitions while rational-only numerical export refuses. Bindings separately exports rational, rational-times-π and rational-over-π factors; scalar `PiEnclosure` and matrix `PiConstant`/`ConversionContract::certify_pi` supply the explicit native numerical path. Other expressions, including π+1 and e, retain that exporter's `UnsupportedExactConstantExport` refusal. Exact descriptor identity and checked judgments are machine-independent; process-local handles and allocation order are not portable identities.

## In the LC target · `sec:cas:lc-target`

**Observation (LC closing scope)** · `obs:cas:lc-closing-scope`

The [LC closing register](../../docs/design/lc-resonance.md) distinguishes this crate's tested LC component contracts from the remaining driven-plan, any-direction relation and reproducibility obligations.

For `L=25 mH=1/40 H` and `C=10 µF=1/100000 F`, the characteristic equation is `s²+1/(LC)=0`. On the Real stratum `L>0, C>0`, its two Complex roots are `±i/√(LC)=±2000i s⁻¹`. The angular-frequency relation gives `ω₀=2000 rad/s`; the distinct cyclic-frequency relation gives `f₀=1000/π Hz`. CAS supplies exact root selection, membership, factor identity and completeness evidence. Bindings must supply the physical interpretation and retain the original denominator and positivity premises.

The implemented mixed family `z²-r=0` supports negative-radicand pieces with positive Real square-root witnesses and explicit transport from the base stratum. The original two-parameter determinant has checked coefficient transport under separate positive `L` and `C` guards, including fresh replay against independently assembled exact coefficient syntax. The original complete root/factor certificate is implemented and consumed by bindings `LcSpectralLaw::check` and matrix `Heap::evaluate_lc_spectrum`/`publish_lc_spectrum`. The current route table in `docs/design/lc-resonance.md` also records native operator/root covariance, the separate correlated quantity ω₀ chain and explicit native certified π conversion, with their positive/refusal evidence and remaining adapters. A symbolic root proof certifies neither a floating eigenvalue enclosure nor a phase branch or trajectory.

The original LC determinant yields complete root/factor coverage under the two original positive guards, without a supplied reciprocal guard. The producer derives `Positive(L*C)`, transports it into the total context, and explicitly cites its local premise slot in the existing `root.select` certificate. Scalar membership interprets the original Real base map through the same checked projection dispatcher as component equality; original map identities, projection predicates and divisors remain mandatory. No inference rule or wire field is added. The original occurrence graph retains four divisor occurrences in order, and nested family arguments retain their actual bodies. Missing signs refuse as `MissingUnitProof`; missing original divisors, changed strata, missing compatibility and incomplete root/factor sets refuse exactly.

`lc_original_root_factor_theorem_replays` pins 533,865 request-generation Work, 4,238 coefficient operations, four coefficient maps and a degree-two tower. The bounded default policy is used for this request; the two missing-sign requests each use 439,929 Work, and the missing-domain refusal uses 3,638. Direct theorem checking and fresh replay retain their separate figures. The current Work pins include request-key scratch events as described in the Stable collection order rule and Fallible ordered scratch accounting decision in `docs/design/descriptor-binding.md`. Direct theorem construction and checking each use one Work entry; the 6,140-byte coverage witness replays in a proof-free receiver with 6,140 Work under the 2,000,000 default. An independent rational quotient-ring oracle checks both returned tuples and the full product at four positive parameter pairs, including `L=1/40, C=1/100000`. The symbolic and spectral lowerings in `docs/design/lc-resonance.md` consume this original root/factor judgment while retaining the original source, context and denominator inventory. Compatibility-slot collection pins 7 Work and 8 staged bytes for the filtered fixture, including foreign contexts and other regions, and zero Work/payload for empty inputs. Scalar base transport pins 205 Work and 576 staged bytes and refuses a missing projection; each nonempty boundary is exercised at `N` and `N−1`, including prior Work.

Subscriber-computed replay attribution records one 6,140-Work byte entry and zero internal Work. Semantic resource usage remains visible for constructive existence, exclusion, rule checking and inventory. The full-replay oracle separately checks witness encoding, wire and syntax admission, complete judgment comparison, application and conclusion reconstruction. The observer changes no production accounting or proof authority; cumulative refusal and restoration tests check its collection contract.

Replay compares incoming bytes with the canonical encoding independently produced while sealing the checked graph. Exact local judgment identity avoids rebuilding two portable keys; unequal local judgments retain the full portable comparison, including unordered cover members. Ready canonical descriptors are retained through table ordering, so each descriptor is encoded once. Current LC replay costs 6,140 Work for 6,140 supplied bytes, including every primitive and comparison within one paid owner. Retained-identity walks and their resource checks still run; stored evidence and canonical bytes remain unchanged. A test-only full-replay oracle retains independent encoding and comparison and agrees on success and every changed LC premise. Exact Work and `ReplayWork` boundaries include prior caller Work and atomic rollback. Public fallback tests accept cover permutations and reject an omitted member.

Compact empty-region certificates use one child-before-parent DAG of checked-cover splits, local sign or full-factor contradictions, and earlier checked empty lemmas. Every split consumes its complete cover; each leaf requires an original zero guard and exact nonvanishing evidence, with a defined equality and the entire displayed scalar product for factor leaves. Conditions from all premises remain attached. `Cas::trim_emptiness` discards dead exploration and shares exact region identities within one fixed context and premise frame, without granting proof authority. `region.decide` version 2 checks the result independently; `NRZCAS05` is the sole witness format, and all older magic values refuse. Logical policy 28 includes `diff.sqrt@1` and `diff.chain-step@1` at weight 2, `trig.reduction@1` and `trig.support@1` at scalar-law transition-family weight 2 and `trig.phase-argument@1` at original phase-statement weight 1, and retains the existing weights, including `trig.pythagorean@1` at weight 2 and the nine finite object schemas with `series.source@1` plus `series.residual@1` at weight 8, with 116 registered primitives, 95 non-solving entries and 114 available entries, including 19 executable solving rules among 21 solving entries. `Cas::family_empty_piece` cites the checked empty region through `solve.split` version 2, retaining an explicit empty solution branch and the same `FamilyPiece` descriptor accepted by `family_cover`. The original domain and predicate remain mandatory. LC nonvanishing uses checked sign leaves inline and shares their interpreted subjects within the exact application frame. The component route requires an explicitly cited checked sign or empty-set premise before applying the new factor implication. The shared sign-leaf checker authenticates original strict guards and premises; the monomial implication excludes zero only through covered factors and a nonzero ground coefficient. Complete factor identities and all original divisor occurrences still check. Synthetic zero-region graph records are unnecessary for these cheap derived leaves, so the original 6,140 witness bytes are unchanged. Repeated derivation is replaced by exact comparisons against anonymous local facts, while the complete earlier exclusion algorithm remains an independent test oracle. A portable cache is available separately for more expensive lemmas. The retained-empty-piece fixture uses 4,173 generation Work, 63,866 independent checking Work and 184,108 fresh replay Work for 1,775 bytes. Production rule checking is 703 Work; fresh replay rule checking is 2,550, including 728 in the emptiness DAG itself. The remaining costs are syntax, admission and publication, including one canonical encoding in each operation. Generation consumes an already checked empty proof while fresh replay checks its full dependency closure. The replay path already reuses the encoding produced by sealing; it performs no second canonical encoding.

## Work observation · `sec:cas:work-observation`

**Definition (Boundary receipt protocol)** · `def:cas:work-observation-protocol`

`tracing` is a normal dependency with `std` and without attribute macros. CAS emits fixed `nrz.work.phase` spans with family, revision and owner fields; rule, phase and operation are values. Ledgerless rule and purpose wrappers retain the existing attribution vocabulary. Charged helper boundaries carry an owner-qualified ledger incarnation, entry/exit Work snapshots, outcome and refusal reason. A phase can close an entered interval and resume on another projected parent without absorbing the suspended gap. `nrz.work.ledger` reports creation and destruction, the transfer control uses `nrz.work.transfer` to link a private ledger to a parent's existing debit, and `nrz.observer.loss` reports identity exhaustion. Observation neither adds nor refunds a Work unit. The generic `Budget::work` method performs only deterministic checking and consumption. `Budget::with_work_phase` exposes the same receipt boundary to consumers through static family and operation names, retaining the original ledger identity and disabled path without a new Work tariff.

**Rule (Subscriber reconciliation and bounded test collection)** · `rule:cas:work-observation-reconciliation`

The hand-written test subscriber projects the entered stack independently onto each ledger, across foreign-ledger and ledgerless spans. It subtracts only immediate projected children's inclusive deltas and sums a resumed span's closed intervals. Each ledger reconciles classified receipts plus an explicit unclassified remainder before transfer links are checked. Incarnations are lazy nonwrapping process-local generations qualified by the CAS owner, independent of storage addresses; copying an identity starts a fresh incarnation. Private ledgers report their final counters before destruction. The observer separately caps live spans, entered depth, ledger windows, aggregate receipt keys and transfer records at 4,096 entries for `measured`; it aggregates completed intervals instead of retaining their complete history. Each stored text field is capped at 512 bytes; overlong values mark loss. Reports expose the capacity, peak live spans and entered depth, retained ledger/receipt/transfer populations, state-mutating callback count and time including lock acquisition. These population counts describe observer storage separately from Work; they do not estimate allocator overhead or process resident memory. Callback timing excludes tracing dispatch/interest checks, final report rendering and the arithmetic between callbacks. Capacity loss, poisoned state, cross-thread mutation, missing snapshots, reused identities, decreasing counters and impossible subtraction mark the evidence incomplete. Arithmetic keeps its ordinary result, and `measured` rejects incomplete evidence in the harness. Concurrent independent observation uses separate scoped subscribers and separate ledgers.

**Example (Migration controls and named fixture receipts)** · `ex:cas:work-observation-evidence`

The complete charge-hook baseline contains 35 captured records: one repeat from overlapping test filters, leaving 34 ordered measurements and 33 distinct named snapshots from replay, refusal, empty-family and anonymous-lemma-cache fixtures. The subscriber compares each measurement in its test’s recorded order, including repeated warm-cache observations, and every positive rule/phase/location bucket and retains the baseline's successful zero-charge scopes as zero-delta boundary receipts. No literal Work pin changes. The A/L–B/M–C/L control gives A inclusive 10 and exclusive 5, C 5 and independent M 7 (`test:crate:work-tracing-projected-ledgers`); replacing B with a ledgerless wrapper preserves L's 10 (`test:crate:work-tracing-ledgerless-projection`). Deeper descendants, disjoint siblings and a nonzero remainder reconcile separately (`test:crate:work-tracing-ledgerless-remainder`). Suspension/resumption excludes the gap and uses the current projected parent (`test:crate:work-tracing-suspension`). Refusal retains the charged prefix while rejected charges leave every counter unchanged, with identical enabled and disabled results (`test:crate:work-tracing-refusal-equivalence`). Copied identities, private ledgers, destruction/recreation and existing-debit transfers have separate controls (`test:crate:work-tracing-ledger-incarnations`), (`test:crate:work-tracing-transfer-reconciliation`). Loss and invalid boundaries reject the observation without inventing a mathematical refusal (`test:crate:work-tracing-observer-loss`), (`test:crate:work-tracing-invalid-boundaries`). Increasing a repeated operation from eight to 128 intervals retains one ledger and one receipt, with one live span and one entered interval at peak; field overflow marks evidence incomplete (`test:crate:work-tracing-bounded-collection`). Boundary coverage in this slice is limited to the migrated fixture routes. Other entry points can retain a nonzero remainder and do not acquire a complete-coverage claim.

Scoped subscriber fixtures hold one test-only guard through subscriber installation, observation and destruction, so process-wide interest rebuilds cannot perturb another fixture's receipts. The default parallel harness checks the complete named baselines. Dedicated controls hold that guard around their own concurrent threads: sometimes-interest rejects fields after checking the actual phase metadata (`test:crate:work-tracing-sometimes-dispatcher`); foreign always-interest leaves the current `NoSubscriber` without prepared fields or ledger identities (`test:crate:work-tracing-foreign-always-dispatcher`); and 256 subscriber lifetimes overlap disabled assertions while each enabled thread's rule/phase/location receipt remains exact (`test:crate:work-tracing-concurrent-dispatchers`). The controls exercise rule and purpose scopes, direct phases, both helper macro forms and ledger lifecycle events. A fresh-callsite control registers on an unsubscribed thread while the sole subscriber lives on another thread, then confirms that the subscriber can still enable the site (`test:crate:work-tracing-foreign-registration`). Omitting only the temporary registration dispatcher makes that control fail its assertion against cached never-interest. Production filtering has no test guard.

**Procedure (Disabled observer probe)** · `alg:cas:work-observation-probe`

The disabled-field control checks that operation-field preparation and ledger identity assignment do not occur (`test:crate:work-tracing-disabled-fields`). The hot gate reads the static/global level and the actual phase callsite's cached interest without registering or calling a dispatcher. Never-interest or level-off reaches the ordinary body directly. Every other branch enters one cold, non-inlined helper that runs the body itself whether observation is enabled or rejected. The tracing registry updates the callsite's atomic interest; first-use registration also stays on that cold route. Registration retains a temporary inactive dispatcher so tracing-core's sole-dispatcher shortcut cannot derive global never-interest from the registering thread's unrelated default. The temporary dispatcher and growth of tracing's custom-callsite registry are one-time cold costs outside the cached-path measurement. The gate, current-dispatcher query and span construction share the same metadata and field inventory. Both always-interest and sometimes-interest require the current dispatcher's enablement check before fields, ledger identity or snapshots are prepared. Thus a disabled thread concurrent with an enabled subscriber pays the cold call, registration-state check and dispatcher lookup but prepares no observation fields. Rule and purpose wrappers and ledger lifecycle events use the same dispatcher rule. A per-ledger test-only counter distinguishes this cold rejection from the cached-never route, whose counter stays zero. The filtering control rejects phases under a live subscriber while leaving lifecycle events enabled (`test:crate:work-tracing-filtered-fields`).

Run `taskset -c 31 cargo test --locked --release -p nrz-cas --lib work_tracing_disabled_overhead -- --ignored --nocapture` on the recorded compute CPU. The ignored probe registers the phase outside timing, then compares the same ordinary helper with and without its boundary under `NoSubscriber`. It discards one warm-up pair and alternates pair order over nine runs of 10,000,000 operations. It prints both raw nanoseconds per operation and the median paired difference, with no timing pass band (`test:crate:work-tracing-disabled-overhead`). The scoped `NoSubscriber` supplies no maximum-level hint, leaving the global maximum at TRACE, so this measures the cached-never route rather than only a level-off shortcut. Every warm-up and timed run asserts zero cold-function entries.

The measured incremental cost is **below what this probe resolves on the shared node**. The paired medians are −0.926929 ns/helper for batch A and +0.581808 ns/helper for batch B. These are raw differences, not a negative cost or a reliable positive overhead estimate. Batch A uses direct cold registration; batch B includes the temporary registration dispatcher and inline wrapper/lifecycle rejection described here. Both disassemblies have the same cached-never helper gate and ordinary body. In batch B, plain-helper timings alone range from 2.309070 to 5.450483 ns, several times the median difference. Separate function placement, front-end effects and shared-host timing variation prevent these pairs from isolating the small gate cost. No timing bound on complete CAS operations or enabled observation follows.

The environment for both batches is rustc 1.101.0-nightly (`c980177d8`, 2026-11-06), LLVM 23.1.5, `x86_64-unknown-linux-gnu`, Linux 7.2.11-200.fc44.x86_64, on an AMD Ryzen 9 5950X with 32 hardware threads. `taskset -c 31` pins the test to one hardware thread; the account affinity is 0–31 and `nproc` reports 30. The release profile is Cargo's default, with `RUSTFLAGS` unset and no `CARGO_PROFILE_*` overrides. Batch A has 1/5/15-minute load averages 38.25/38.30/32.38 before and 36.95/38.03/32.32 after measurement. Batch B has 22.70/23.17/25.61 before and after measurement. Both print `max_level=trace` and pass every zero-cold-entry assertion.

Release disassembly shows the global-level access through the global offset table, the cached-interest byte load, two tests and two conditional branches before the ordinary body. The cached-never route has no calls, register pushes, pops or stack frame. The cold branch alone saves `rbx` around its call to `observed_context`; registration, dynamic filtering and span storage stay there. The remaining gate loads and branches account for the structural cost even though the paired timing cannot resolve its isolated latency. No field preparation, identity assignment, ledger snapshot or observer allocation occurs on the measured cached-never route.

|Batch|Run|Plain (ns/helper)|Instrumented (ns/helper)|
|-----|---|----------------:|-----------------------:|
|A|0|2.996984|2.070055|
|A|1|3.443141|2.359459|
|A|2|3.889645|2.461689|
|A|3|2.870514|1.968741|
|A|4|3.499130|2.172496|
|A|5|3.166272|2.258351|
|A|6|3.228458|2.273455|
|A|7|2.837185|2.166085|
|A|8|2.808030|2.339654|
|B|0|3.895985|3.714855|
|B|1|3.405319|3.566327|
|B|2|3.852192|4.433999|
|B|3|3.275798|4.054275|
|B|4|5.450483|4.056582|
|B|5|4.314604|4.133018|
|B|6|3.345823|5.289150|
|B|7|2.309070|3.403494|
|B|8|2.997743|4.536720|

## Formal series objects · `sec:cas:formal-series-objects`

`series::SeriesObject` admits exact Q coefficients at a rational centre and a declared Real coordinate. The complete field, centre, coordinate, scope, context and positive coefficient count participate in identity; trailing zeros remain explicit. `Draft::SeriesObject` admits syntax only. Admission reserves 64 logical bytes per retained dependency before resolving references; this is the per-dependency accounting schedule, not an additional limit. Coordinate-dependent centres or coefficients are malformed scope evidence; independent exact values outside Q retain the typed unsupported-capability refusal. The graph owns the payload, and portable record 38 uses schema 1 in the Logic layer with no distribution space. A syntax-only root cannot become a checked conclusion. These objects do not reinterpret `Operator::Series`, `Task::Series` or `Statement::Germ`.

The existing `JetOrder` ceiling bounds the highest known exponent n−1; cumulative `JetEntries` accounts for the n visited coefficient positions. `ComponentBits` bounds each rational component. No default limit changes. Admission prepays the resolved references and dependency workspace; substitution preserves immutable interpretation and context axes and re-admits the transformed object. An arbitrary expression cannot replace the declared coordinate. Arithmetic schemas, source production, composition, centre changes and germ bridges require separate checked authority.

## Formal emptiness schemas · `sec:cas:empty-schemas`

`proof::EMPTY_SCHEMAS` gives each formal emptiness lemma and hypothesis kind a name, semantic version, repository label, statement and premise shapes. Applications remain anonymous: their identity retains the complete original statement, declarations, context, stratum, premises, representation and proof revision. A formal schema name never substitutes for that instance identity. Qualified hypothesis frames and slots retain the original assumptions.

The register describes the existing cover, sign, factor and lemma checks together with the zero-set and monomial exclusion inferences. Its metadata grants no proof authority: the closed checker reconstructs each application and retains its complete conditions. The complete primitive register follows; the formal hypothesis-kind register names the retained premise shapes.

**Theorem (Empty split)** · `thm:cas:empty-split`

Formal schema `empty.split`, version 1. A complete exact cover of empty members has an empty parent. Required premises: Checked cover and one earlier empty node for every member. Standing: Lemma; instances are CAS-checked.

**Theorem (Empty sign)** · `thm:cas:empty-sign`

Formal schema `empty.sign`, version 1. A true zero guard contradicts a strict sign or nonzero fact for the identical subject. Required premises: True zero guard and a checked containing strict fact. Standing: Lemma; instances are CAS-checked.

**Theorem (Empty factor)** · `thm:cas:empty-factor`

Formal schema `empty.factor`, version 1. A defined complete product of nonzero factors cannot equal zero. Required premises: Defined full factor identity, nonzero scalar and all positive-multiplicity factors. Standing: Lemma; instances are CAS-checked.

**Theorem (Empty lemma)** · `thm:cas:empty-lemma`

Formal schema `empty.lemma`, version 1. An earlier empty-region theorem proves the identical region empty. Required premises: Checked empty theorem in the identical context and premise frame. Standing: Lemma; instances are CAS-checked.

**Theorem (Empty zero set)** · `thm:cas:empty-zero-set`

Formal schema `empty.zero-set`, version 1. A defined scalar whose exact zero set is empty is nonzero on its original base. Required premises: Checked empty zero set and independently checked subject definedness. Standing: Lemma; instances are CAS-checked.

**Theorem (Empty monomial)** · `thm:cas:empty-monomial`

Formal schema `empty.monomial`, version 1. A nonzero monomial supplies nonzero factors for another exact monomial. Required premises: Defined nonzero monomials in one formal frame and a nonzero ground coefficient. Standing: Lemma; instances are CAS-checked.

**Assumption (Empty zero)** · `assum:cas:empty-zero`

Formal schema `empty.hyp.zero`, version 1. The identical subject equals literal zero on a true ancestor guard. Required premises: Qualified region ancestry and exact subject syntax. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Empty strict)** · `assum:cas:empty-strict`

Formal schema `empty.hyp.strict`, version 1. A strictly positive or negative Real subject is defined and nonzero. Required premises: Checked strict sign or literal true strict guard on a containing region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Empty nonzero)** · `assum:cas:empty-nonzero`

Formal schema `empty.hyp.nonzero`, version 1. The identical subject is defined and nonzero on a containing region. Required premises: Checked nonzero premise or literal true nonzero guard. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Empty identity)** · `assum:cas:empty-identity`

Formal schema `empty.hyp.identity`, version 1. The exact subject and displayed product are both defined and equal. Required premises: Checked defined equality in the identical context on a containing region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Empty cover)** · `assum:cas:empty-cover`

Formal schema `empty.hyp.cover`, version 1. The exact parent is covered by every retained member. Required premises: Independently checked cover with no missing or duplicate member. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Empty empty)** · `assum:cas:empty-empty`

Formal schema `empty.hyp.empty`, version 1. The exact region has no assignments under the retained conditions. Required premises: Earlier checked empty-region theorem in the identical context. Standing: Hypothesis; every undischarged use remains conditional.

**Theorem (Anonymous lemma reuse)** · `thm:cas:lemma-cache`

Formal schema `lemma.cache`, version 1. A sealed local theorem is reusable only under its complete canonical judgment and proof bytes. Required premises: Identical relation, declarations, context, stratum, ordered premises, representation, proof revisions and local proof owner. Standing: Lemma; instances are CAS-checked.

`AnonymousLemmaCache` is caller-owned retention of a checked ground lemma. The complete portable judgment and derivation identify its original checked instance; retaining it does not generalize its parameters or premises. Its linked contracts are (`rule:cas:lemma-cache-key`), (`rule:cas:lemma-cache-lifetime`), (`rule:cas:lemma-cache-transaction`), (`rule:cas:lemma-cache-accounting`) and (`ex:cas:lemma-cache-evidence`). Cheap sign consequences remain inline when constructing a portable proof key would cost more than deriving the consequence.

**Rule (Portable lemma proof key)** · `rule:cas:lemma-cache-key`

The collision-free content key is the complete canonical expected judgment together with the complete canonical proof bytes, qualified by receiving-store authentication. It includes relation, declarations, context, stratum, ordered premises, representation and every used primitive revision. This is a proof key, distinct from `ReuseKey`, which omits derivation. Different valid proof bytes require independent replay and may become a separate entry; altered invalid bytes cannot borrow a retained theorem with the same displayed conclusion. A hit returns the original sealed witness without rule replay, graph publication or byte substitution, preserving that exact checked judgment and its evidence bytes. A retained theorem establishes only its original premises and bounds; it does not certify changed numerical inputs or promise identical results from different numerical executions.

**Rule (Portable lemma ownership and lifetime)** · `rule:cas:lemma-cache-lifetime`

The caller owns each canonical expected key and sealed `VerifiedWitness` until the cache is dropped. Lookup authenticates the receiving owner, memo generation, witness's store token and live proof root; portable byte equality alone cannot import another owner's handles. Previously committed proof nodes and sealed witness bytes remain immutable, but rollback conservatively invalidates cache eligibility while discarded logical identities remain permanently unavailable. A subsequent use must independently replay and append a current entry; saturation disables hits instead of wrapping. The same namespace condition protects graph-owned judgment reuse under (`rule:cas:shared-judgment-ledger`), without changing proof authority or portable bytes. Destruction of the receiving store leaves the owned witness bytes in the cache but no live graph to cite; a new store independently checks its own entry. Entries from other owners, earlier generations or missing roots are not evicted or refreshed in place: they remain retained and charged, and a successful replay appends another entry. Portable bytes can outlive the producing graph, while live proof references belong to the receiving owner; neither grants authority over a changed numerical attachment.

**Rule (Portable lemma replay transaction)** · `rule:cas:lemma-cache-transaction`

One cache miss reserves the new entry, independently replays the supplied proof and reserves vector capacity inside a graph transaction. Only successful replay and allocation publish the entry; any refusal leaves the cache's earlier entries and byte total intact and retains all spent Work. A successful public replay commits independently of a later consumer operation: failure of that later consumer does not undo the earlier cache admission. Cache publication belongs to the successful replay; the caller-owned cache is not part of a consumer's separate graph journal. If internal composition encloses a successful replay in a graph transaction that later rolls back, the cache retains its sealed entry, but the changed generation makes it ineligible; its cloned proof root and witness getter remain invalid after later proof admission (`test:unit:lemma-cache-recycled-proof-refusal`). Its immutable proof authority and the independent fresh-store checker remain the authority for (`rule:cas:lemma-cache-key`).

**Rule (Portable lemma scan and storage account)** · `rule:cas:lemma-cache-accounting`

Entries are scanned in insertion order, stopping at the first authenticated complete match. The complete constructed expected-judgment key and supplied proof bytes prepay q+1 Work once before search, including an empty cache. Every visited entry is authenticated and compared without an additional discovery debit; a miss visits every retained entry, and no eviction or separate lookup index hides that bounded linear search. Expected-judgment validation and key construction remain charged on hits. A new entry reserves `8 * (key_bytes + proof_bytes) + 1024` bytes for its conservative key, sealed witness and metadata envelope, charges that amount as admission Work and then pays independent replay Work. The cache's entire retained total is checked against `OutputBytes` and reserved beside the new key, new entry, caller payload and replay scratch under `StagedPayloadBytes`, with caller/store ceilings intersected throughout. Entry count obeys `Vertices`. The cache's owned bytes are separate from the graph's anonymous-judgment total under (`rule:cas:anonymous-judgment-accounting`); portable retention does not add an anonymous-judgment vertex. Failed reservations restore allowances without refunding Work.

**Example (Portable lemma literal evidence)** · `ex:cas:lemma-cache-evidence`

For reflexivity of the declared real `x` on its ambient real stratum, the canonical expected key is 279 bytes and the proof is 326 bytes. Cold replay into the producing store, with an empty cache, costs 14,230 Work; the single-entry warm hit costs 7,784, including 606 Work prepaid for the complete request key. Retention is 5,864 bytes; cold and warm staged peaks are 13,823 and 11,672 bytes before unrelated caller payload. The literal N/N−1 tests add seven prior Work and 31 caller bytes, without discovering their expected limits from the implementation (`test:unit:lemma-cache-literal-work`), (`test:unit:lemma-cache-literal-storage`). Three equal-content entries belonging to different receiving stores retain 17,592 bytes: hitting their respective insertion positions visits one, two and three entries for 7,784 Work each (`test:unit:lemma-cache-literal-scan-growth`). The adaptive enforcement tests remain separate (`test:unit:lemma-cache-work-boundaries`), (`test:unit:lemma-cache-storage-boundaries`), (`test:unit:lemma-cache-cold-storage-boundaries`). Complete-key changes and independent receiving owners are controlled by (`test:unit:lemma-cache-revision-is-stale`), (`test:unit:lemma-cache-context-is-stale`), (`test:unit:lemma-cache-authenticates-receiving-store`). Refusal and invalidation controls cover changed expected scope, destroyed or foreign owners, graph rollback, saturated generations and late replay failure preserving earlier entries and spent Work (`test:unit:lemma-cache-scope-refusal`), (`test:unit:lemma-cache-owner-refusal`), (`test:unit:lemma-cache-copied-owner-refusal`), (`test:unit:lemma-cache-committed-generation-lifetime`), (`test:unit:lemma-cache-late-refusal`).

## Formal primitive schemas · `sec:cas:primitive-schemas`

`proof::PRIMITIVE_SCHEMAS` names all 116 registered primitives: 95 non-solving native-weight schemas and 21 solving schemas. `Primitive::formal_schema` borrows the corresponding statement, repository label and semantic version together with the existing typed `PremiseShape`. Its exhaustive dispatch makes new primitive variants require a formal entry; public tests pin every entry and both guide sources in both directions. Anonymous applications retain their complete original identity and conditions.

The entries describe the existing closed checkers and grant no new authority. Every statement is conditional on its stated premises and original domain requirements. The represented `root.isolate` and `solve.local-branch` entries are assumptions with unavailable checkers; naming them never makes an application admissible. Each new Integer and symbolic trigonometric key has a version-one checker and weight four. The checked `diff.sqrt@1` and `diff.chain-step@1` keys have weight two and the checked `trig.phase-argument@1` key weight one; the logical policy is version 28. Register construction is compile-time; lookup returns a static borrow with zero allocated bytes and no logical Work or budgeted traversal.

`trig.half-pi-symbolic@1` retains the exact Integer family frame and the original Real operand. Its ordered proof slots are Integer definedness, original Real definedness and original equality to `Pi*(IntegerEmbed(k)*1/2)`; the checker reconstructs that expression and preserves every inherited hypothesis. This statement has a separate wire tag and leaves the concrete `trig.half-pi-witness@1` unchanged. `trig.periodic@1`, `trig.quadrant-fixed@1` and `trig.quadrant-cover@1` consume original definedness, the symbolic half-Pi proof, original equality to `base + shift`, and a checked modulus-four residue witness or covering certificate. The paired conclusion keeps the original sine and cosine nodes, ordered binder frame and exact guard-to-residue-to-result associations. Each result is checked as the required sine/cosine swap and sign on its guard; the cover rule does not select a member. Original equality, modulus, bounds and cover authority are replayed through the checked premise closure in a fresh store. Consumer proof nodes, residue alternatives and checker work are budgeted; an exhausted call publishes no family theorem.

**Theorem (Primitive case.congruence)** · `thm:cas:primitive-case-congruence`

Formal primitive `case.congruence`, version 1. Local agreement or complete case and domain congruence preserves the stated case relation. Required premises: Mode-specific ordered local equalities, compatibility and complete case/domain evidence. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive case.domain)** · `thm:cas:primitive-case-domain`

Formal primitive `case.domain`, version 1. The exact defined domain of a compatible case is determined by its retained arms. Required premises: Mode-specific case compatibility and domain evidence for all retained arms. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive case.eliminate)** · `thm:cas:primitive-case-eliminate`

Formal primitive `case.eliminate`, version 1. A complete checked cover joins matching restricted conclusions into the stated conclusion. Required premises: A checked cover and matching closed conclusions for every member, with every inherited condition retained. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive case.ordered)** · `thm:cas:primitive-case-ordered`

Formal primitive `case.ordered`, version 1. Ordered source clauses elaborate to native cases on their exact reached regions. Required premises: Mode-specific ordered case evidence and complete source-clause, reach and association inventory. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive case.select)** · `thm:cas:primitive-case-select`

Formal primitive `case.select`, version 1. A selected case arm agrees locally with the case, or determines its actual point ownership. Required premises: Mode-specific association, containment and point-ownership evidence for the exact function and region. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive coeff.evaluate)** · `thm:cas:primitive-coeff-evaluate`

Formal primitive `coeff.evaluate`, version 1. Exact substitution evaluates a coefficient expression to the stated value under its original domain. Required premises: Typed evaluation certificate with exact coefficient algebra, ordered substitutions and all definedness and divisor evidence. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive coeff.identity)** · `thm:cas:primitive-coeff-identity`

Formal primitive `coeff.identity`, version 1. Identical exact coefficient values or transported coefficient expressions satisfy the stated defined identity. Required premises: Typed coefficient certificate and its ordered identity, mapping, projection and nonzero evidence, retaining every original divisor. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive complex.conjugate)** · `thm:cas:primitive-complex-conjugate`

Formal primitive `complex.conjugate`, version 1. Structural complex conjugation transports the stated expression identity under the original declarations. Required premises: Typed conjugation certificate with exact expression induction and compatible selected-root evidence; independent root choices remain distinct. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive ctx.close)** · `thm:cas:primitive-ctx-close`

Formal primitive `ctx.close`, version 1. Closing a local frame preserves its conclusion and every undischarged predicate as a residual. Required premises: A local theorem and its exact region-constructor theorem, followed only by consumed predicate discharge proofs. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive ctx.hypothesis)** · `thm:cas:primitive-ctx-hypothesis`

Formal primitive `ctx.hypothesis`, version 1. A qualified current or ancestor hypothesis holds under that exact frame. Required premises: No ordered proof premises; an exact introducing frame and predicate slot, or local membership slot zero. Standing: Lemma; instances are CAS-checked.

Scalar endpoint checks also retain exact predicate slots from the current frame or its ancestors as qualified hypotheses. Matching includes the predicate kind, original expression identity and declaration frame. Local membership slot zero supplies no predicate authority. Closure consumes matching predicate facts or retains the undischarged predicates as residuals; root assumptions retain their existing representation.

**Theorem (Primitive ctx.weaken)** · `thm:cas:primitive-ctx-weaken`

Formal primitive `ctx.weaken`, version 1. A theorem remains valid under its checked restriction or semantic embedding. Required premises: The original theorem followed by exact subset or family projection evidence; every used assumption is retained or explicitly transported. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive defined.total)** · `thm:cas:primitive-defined-total`

Formal primitive `defined.total`, version 1. Every original operand in the closed numeric structural fragment is defined throughout the exact admissible region of its context, independently of the ambient domain. Required premises: No premises, substitutions or certificate payload; exact header and scope, supported value leaves and constructors, positive integer powers and only nonzero literal rational divisors. Standing: Lemma; instances are CAS-checked.

`Cas::defined_total(function, context, budget)` constructs and checks the original Defined predicate transactionally. Its explicit postorder walk retains repeated operand occurrences, charges the caller's existing ledger, and never partitions the region. The ordinary supplied checker and fresh replay repeat that walk. The exact Product region, original source and assumption-free context remain in the dependency closure, so the result can supply the sole definedness premise for a polynomial seed and its finite evaluated residual. Unsupported operators and zero powers refuse; a literal zero divisor reports `RefutedDomain`. Context consistency remains Unknown even when the witness is unconditional. The piecewise CAS design document specifies the closed fragment under ``def:nrz:cas-piecewise-design-structural-totality`` and the caller-ledger contract under ``rule:nrz:cas-piecewise-design-totality-resources``.

**Theorem (Primitive diff.add)** · `thm:cas:primitive-diff-add`

Formal primitive `diff.add`, version 1. The derivative of an ordered sum is the ordered sum of its derivatives. Required premises: Two ordered operand derivatives on the identical domain and coordinate. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.case-boundary)** · `thm:cas:primitive-diff-case-boundary`

Formal primitive `diff.case-boundary`, version 1. Actual point ownership and matching incident jets determine a point derivative or its finite obstruction. Required premises: The closed boundary mode's ownership and incident jet premises for the identical function, point and sides. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.case-interior)** · `thm:cas:primitive-diff-case-interior`

Formal primitive `diff.case-interior`, version 1. A checked local case equality transports a derivative on an interior region. Required premises: The closed boundary mode's local equality, incidence and derivative premises on the exact region. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.chain-step)** · `thm:cas:primitive-diff-chain-step`

Formal primitive `diff.chain-step`, version 1. One local chain derivative follows from ordered checked derivative cells at the shared value node. For `Div(1,u)`, the checked zero derivative of the literal numerator and the derivative of `u` give the local partial `−q²` over shared `q=1/u`, hence `−q²u′`, with `u≠0` retained. For strict-real `t = u^(1/2)`, the derivative of `u` and the checked zero derivative of the exponent give the local partial `1/(2t)`, with Defined(t) and NonZero(t) retained. Required premises: Each selected cell names its exact operand and coordinate; local identity and all domain guards are reconstructed. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.constant)** · `thm:cas:primitive-diff-constant`

Formal primitive `diff.constant`, version 1. A rational or named constant has zero derivative in a declared Real coordinate. Required premises: No ordered proof premises; the exact constant and declared coordinate. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.integer-power)** · `thm:cas:primitive-diff-integer-power`

Formal primitive `diff.integer-power`, version 1. A fixed integer power has the checked power-rule derivative on its strict domain. Required premises: One base derivative on the identical domain and coordinate, with literal exponent and strict base requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.jacobian)** · `thm:cas:primitive-diff-jacobian`

Formal primitive `diff.jacobian`, version 1. An ordered matrix of checked partial derivatives is the Jacobian of the ordered output vector. Required premises: One ordered derivative premise per output and coordinate cell, with matching declarations and domain. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.neg)** · `thm:cas:primitive-diff-neg`

Formal primitive `diff.neg`, version 1. The derivative of a negation is the negated derivative. Required premises: One derivative of the original operand on the identical domain and coordinate. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.product)** · `thm:cas:primitive-diff-product`

Formal primitive `diff.product`, version 1. The derivative of a scalar product is the sum of the two ordered product-rule terms. Required premises: Two ordered operand derivatives on the identical domain and coordinate, retaining original definedness. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.quotient)** · `thm:cas:primitive-diff-quotient`

Formal primitive `diff.quotient`, version 1. The derivative of a quotient is the quotient-rule numerator over the squared denominator. Required premises: Two ordered operand derivatives on the identical domain and coordinate, retaining the original nonzero denominator. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.sqrt)** · `thm:cas:primitive-diff-sqrt`

Formal primitive `diff.sqrt`, version 1. The strict-real half power has derivative (1/(2t))v for the identical root t and checked derivative v of its base. Required premises: Two ordered derivatives on the identical domain and coordinate: that of the base, then the zero derivative of the exponent, which is exactly one half. The factor t is the differentiated subject by graph identity. Defined(t) and NonZero(t) are retained and together mean u > 0. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.sub)** · `thm:cas:primitive-diff-sub`

Formal primitive `diff.sub`, version 1. The derivative of an ordered difference is the ordered difference of its derivatives. Required premises: Two ordered operand derivatives on the identical domain and coordinate. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.transport)** · `thm:cas:primitive-diff-transport`

Formal primitive `diff.transport`, version 1. A derivative result can be replaced by a defined equal result. Required premises: One derivative followed by a defined equality from its result, on the same domain. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive diff.variable)** · `thm:cas:primitive-diff-variable`

Formal primitive `diff.variable`, version 1. A declared scalar coordinate has derivative one in itself and zero in another declared Real coordinate. Required premises: No ordered proof premises; exact declaration identities and coordinate. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.ae)** · `thm:cas:primitive-dist-ae`

Formal primitive `dist.ae`, version 1. Functions equal away from a checked finite exceptional set induce equal regular distributions. Required premises: Closed almost-everywhere mode evidence for both regular embeddings and the complete finite exceptional-set equality. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.affine-pullback)** · `thm:cas:primitive-dist-affine-pullback`

Formal primitive `dist.affine-pullback`, version 1. An invertible affine change pulls a delta back with the reciprocal absolute Jacobian. Required premises: No ordered proof premises; both exact spaces, affine inverse, support point and nonzero slope certificate. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.delta-multiply)** · `thm:cas:primitive-dist-delta-multiply`

Formal primitive `dist.delta-multiply`, version 1. Multiplication of a delta derivative by a smooth function obeys the finite signed derivative formula. Required premises: Closed multiplication-mode smoothness and support evidence, including every required derivative at the exact support point. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.delta-pair)** · `thm:cas:primitive-dist-delta-pair`

Formal primitive `dist.delta-pair`, version 1. A delta derivative paired with a smooth test equals the signed test derivative at its support point. Required premises: Closed pairing-mode membership and smooth test evidence at the exact interior support point and derivative order. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.derivative)** · `thm:cas:primitive-dist-derivative`

Formal primitive `dist.derivative`, version 1. Distribution differentiation respects the checked linear derivative identities in the stated space. Required premises: Closed derivative-mode ordered distribution and derivative premises with exact positive order and coordinate. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.jump)** · `thm:cas:primitive-dist-jump`

Formal primitive `dist.jump`, version 1. The distribution derivative of a piecewise polynomial includes the exact jumps at its retained boundaries. Required premises: Closed jump-mode regular embedding, complete partition and oriented jet premises for every contributing boundary. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.linear)** · `thm:cas:primitive-dist-linear`

Formal primitive `dist.linear`, version 1. Exact linear combinations preserve distribution membership, equality and scalar action in one space. Required premises: Closed linear-mode ordered membership, equality or action premises with exact scalar coefficients. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.primitive-unique)** · `thm:cas:primitive-dist-primitive-unique`

Formal primitive `dist.primitive-unique`, version 1. Distributions with equal first derivatives on a connected open interval differ by a constant distribution. Required premises: Two derivative premises, with a third equality premise exactly when their derivative expressions differ. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.regular)** · `thm:cas:primitive-dist-regular`

Formal primitive `dist.regular`, version 1. A function with checked local integrability defines a regular distribution on its exact space. Required premises: Closed regularity-mode evidence for the original function and space, including every required partition or jet premise. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.simple-zero-pullback)** · `thm:cas:primitive-dist-simple-zero-pullback`

Formal primitive `dist.simple-zero-pullback`, version 1. A polynomial delta pullback is the sum over all simple preimages weighted by reciprocal absolute slopes. Required premises: No ordered proof premises; complete rational-root factorization, distinct simple preimages, exact spaces and inverse-Jacobian evidence. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.smooth)** · `thm:cas:primitive-dist-smooth`

Formal primitive `dist.smooth`, version 1. A checked smooth function is an admissible distribution multiplier on its exact space. Required premises: Closed smoothness-mode polynomial or jet evidence with the required domain and order. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive dist.support-action)** · `thm:cas:primitive-dist-support-action`

Formal primitive `dist.support-action`, version 1. A supported distribution acts only through the checked test data on its exact support. Required premises: Closed support-action mode premises for the distribution, test function and exact support relation. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.add-associate)** · `thm:cas:primitive-eq-add-associate`

Formal primitive `eq.add-associate`, version 1. An ordered scalar sum equals its right-associated form. Required premises: No ordered proof premises; three original scalar operands and their domain requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.add-commute)** · `thm:cas:primitive-eq-add-commute`

Formal primitive `eq.add-commute`, version 1. Scalar addition commutes on the common defined domain. Required premises: No ordered proof premises; both original scalar operands and their domain requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.add-inverse)** · `thm:cas:primitive-eq-add-inverse`

Formal primitive `eq.add-inverse`, version 1. A scalar plus its negation equals zero on its defined domain. Required premises: No ordered proof premises; the identical original scalar and its negation. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.add-zero)** · `thm:cas:primitive-eq-add-zero`

Formal primitive `eq.add-zero`, version 1. Adding a right zero preserves a defined scalar. Required premises: No ordered proof premises; the original scalar and literal zero. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.cancel)** · `thm:cas:primitive-eq-cancel`

Formal primitive `eq.cancel`, version 1. The quotient of an identical nonzero numerator and denominator equals one. Required premises: No ordered proof premises; the identical original scalar with its nonzero requirement. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.congruence)** · `thm:cas:primitive-eq-congruence`

Formal primitive `eq.congruence`, version 1. Replacing an operand by a defined equal operand preserves the enclosing scalar expression. Required premises: One equality and an exact ordered operand path, with all original domain requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.distribute)** · `thm:cas:primitive-eq-distribute`

Formal primitive `eq.distribute`, version 1. A left scalar factor distributes over a sum. Required premises: No ordered proof premises; the original factor and summands with their domain requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.integer-power)** · `thm:cas:primitive-eq-integer-power`

Formal primitive `eq.integer-power`, version 1. Strict integer powers obey the checked recurrence on their original defined domain. Required premises: No ordered proof premises; literal integer exponent and all strict base requirements, including a nonzero base for exponent zero. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.mul-associate)** · `thm:cas:primitive-eq-mul-associate`

Formal primitive `eq.mul-associate`, version 1. An ordered scalar product equals its right-associated form. Required premises: No ordered proof premises; three original scalar operands and their domain requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.mul-commute)** · `thm:cas:primitive-eq-mul-commute`

Formal primitive `eq.mul-commute`, version 1. Scalar multiplication commutes on the common defined domain. Required premises: No ordered proof premises; both original scalar operands and their domain requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.mul-one)** · `thm:cas:primitive-eq-mul-one`

Formal primitive `eq.mul-one`, version 1. Multiplying by a right one preserves a defined scalar. Required premises: No ordered proof premises; the original scalar and literal one. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.mul-zero)** · `thm:cas:primitive-eq-mul-zero`

Formal primitive `eq.mul-zero`, version 1. A defined scalar multiplied by a right zero equals zero. Required premises: No ordered proof premises; the original scalar remains required to be defined. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.refl)** · `thm:cas:primitive-eq-refl`

Formal primitive `eq.refl`, version 1. Every expression equals itself wherever its original operands are defined. Required premises: No ordered proof premises; original definedness requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.substitute)** · `thm:cas:primitive-eq-substitute`

Formal primitive `eq.substitute`, version 1. Simultaneous substitution preserves an equality together with all transported domain requirements. Required premises: One equality and a simultaneous substitution of its endpoints and every original requirement. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.sym)** · `thm:cas:primitive-eq-sym`

Formal primitive `eq.sym`, version 1. Defined equality is symmetric on the same domain. Required premises: One defined equality with the endpoints reversed. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive eq.trans)** · `thm:cas:primitive-eq-trans`

Formal primitive `eq.trans`, version 1. Two defined equalities with the same middle expression compose on the same domain. Required premises: Two ordered equalities with identical middle expression and domain. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive exact.rational)** · `thm:cas:primitive-exact-rational`

Formal primitive `exact.rational`, version 1. A supported operation on rational literals equals its exact rational result. Required premises: No ordered proof premises; exact literal operands and defined arithmetic. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive extension.adjoin)** · `thm:cas:primitive-extension-adjoin`

Formal primitive `extension.adjoin`, version 1. Adjoining a checked root satisfies its monic defining polynomial in the exact extension. Required premises: Typed root-adjunction certificate with exact base algebra, defining polynomial and selected generator evidence. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive extension.split)** · `thm:cas:primitive-extension-split`

Formal primitive `extension.split`, version 1. A complete coprime factorization splits the exact extension into its stated components. Required premises: Typed split certificate with complete factor identity, coprimality and component projection evidence. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive extension.unit)** · `thm:cas:primitive-extension-unit`

Formal primitive `extension.unit`, version 1. A checked inverse product or Bezout identity proves an extension element is a unit. Required premises: Typed unit certificate with exact algebra, candidate inverse and independently checked product or Bezout evidence. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive integer.affine)** · `thm:cas:primitive-integer-affine`

Formal primitive `integer.affine`, version 1. Finite affine Integer definedness, equality, inclusive order, equality transport, capture-avoiding substitution and checked restriction in a retained family frame. Required premises: The mode-specific ordered premises are checked against every original operand, scoped atom, inequality weight, substitution and frame inclusion. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive integer.euclidean-division)** · `thm:cas:primitive-integer-euclidean-division`

Formal primitive `integer.euclidean-division`, version 1. Euclidean quotient and remainder for a positive exact modulus throughout a retained Integer family. Required premises: One checked `IntegerDefined` premise for the original k; the quotient and remainder graph terms are reconstructed exactly. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive integer.residue-cover)** · `thm:cas:primitive-integer-residue-cover`

Formal primitive `integer.residue-cover`, version 1. The Euclidean remainder partitions the full family domain into exhaustive disjoint guarded residues. Required premises: One checked `EuclideanDivision` premise and the complete ascending guard and quotient association inventory. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive integer.residue-transport)** · `thm:cas:primitive-integer-residue-transport`

Formal primitive `integer.residue-transport`, version 1. Complete guarded source-cover transport through one local witness per source residue. Required premises: Ordered source cover, target definedness and one matching restricted `ResidueWitness` for every ascending source edge. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive integer.residue-witness)** · `thm:cas:primitive-integer-residue-witness`

Formal primitive `integer.residue-witness`, version 1. A supplied quotient and remainder satisfy the exact equation and Euclidean bounds throughout the retained frame. Required premises: Six ordered checked slots: defined k, q and r, exact equality, lower bound and upper bound. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive integral.case-split)** · `thm:cas:primitive-integral-case-split`

Formal primitive `integral.case-split`, version 1. A complete finite polynomial interval partition integrates to the sum of its endpoint differences. Required premises: No ordered proof premises; complete cover, finite-point extensions, polynomial antiderivatives and exact endpoint certificates. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive jet.polynomial)** · `thm:cas:primitive-jet-polynomial`

Formal primitive `jet.polynomial`, version 1. Exact polynomial pieces determine a complete finite partition and oriented jets. Required premises: Mode-specific partition, incidence and polynomial coefficient evidence with exact side and boundary roles. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive limit.case-restrict)** · `thm:cas:primitive-limit-case-restrict`

Formal primitive `limit.case-restrict`, version 1. Matching polynomial traces on all required approaches determine the stated finite punctured limit. Required premises: One checked trace per required side, with identical function, boundary, order and value. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive linear.equivalent)** · `thm:cas:primitive-linear-equivalent`

Formal primitive `linear.equivalent`, version 1. Exact reversible row and coordinate transformations preserve the original linear solution set. Required premises: Typed linear certificate with full matrices, checked inverse transformations, unit pivots and strict original domains. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive orbit.cover)** · `thm:cas:primitive-orbit-cover`

Formal primitive `orbit.cover`, version 1. Checked permutation images of retained representatives cover the stated solution orbit. Required premises: Typed orbit certificate with exact action, representatives, every image and complete coverage evidence. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive poly.jets-equal)** · `thm:cas:primitive-poly-jets-equal`

Formal primitive `poly.jets-equal`, version 1. Matching finite coefficient maps prove defined equality in the supported scalar, ordered matrix or affine reading grammar. Required premises: No ordered proof premises; independently reconstructed original expressions and all domain requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive poly.rational-equal)** · `thm:cas:primitive-poly-rational-equal`

Formal primitive `poly.rational-equal`, version 1. Equal cross-multiplied finite coefficient maps prove equality of defined rational expressions. Required premises: No ordered proof premises; every original divisor remains a nonzero requirement. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive poly.square-free)** · `thm:cas:primitive-poly-square-free`

Formal primitive `poly.square-free`, version 1. Exact coprime square-free layers reconstruct the original polynomial with their stated multiplicities. Required premises: No ordered proof premises; exact polynomial identities, GCD and Bezout certificates, and original domain requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive real.cell-exists)** · `thm:cas:primitive-real-cell-exists`

Formal primitive `real.cell-exists`, version 1. A checked Real root count establishes existence of a selected root in its exact cell. Required premises: Typed cell-existence certificate with the corresponding checked count, exact cell and root selection. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive real.root-count)** · `thm:cas:primitive-real-root-count`

Formal primitive `real.root-count`, version 1. An exact Sturm variation certificate determines the number of Real polynomial roots in the stated cell. Required premises: Typed root-count certificate with exact polynomial, endpoint signs, variation evidence and all unit requirements. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive real.sign)** · `thm:cas:primitive-real-sign`

Formal primitive `real.sign`, version 1. Checked ordered-field sign inferences establish the stated sign of a defined Real subject. Required premises: Typed sign certificate with exact ordered sign premises, original strict guards and supported arithmetic or polynomial evidence. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive region.construct)** · `thm:cas:primitive-region-construct`

Formal primitive `region.construct`, version 1. A region constructor satisfies its exact defining membership law. Required premises: No ordered proof premises; the original typed region constructor. Standing: Lemma; instances are CAS-checked.

For `Disjoint`, two strict positive guards over the same base region also suffice when their Real operands are exact negations. So do a strict positive guard on a subject or its exact negation and a guard equating that subject to the literal zero, in either order (`test:integration:region-strict-sign-zero-disjoint`). The original complementary `GuardTrue` and `GuardFalse` case remains admitted; the two nonempty phase charts exercise the opposite-sign case (`test:integration:phase-chart-opposite-sign-cover`).

**Theorem (Primitive region.decide)** · `thm:cas:primitive-region-decide`

Formal primitive `region.decide`, version 2. Exact finite cells or a checked emptiness DAG establish the stated regional relation. Required premises: Zero or more earlier proofs consumed by the certificate, including complete covers and qualified sign, equality or empty-region facts. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive root.binomial)** · `thm:cas:primitive-root-binomial`

Formal primitive `root.binomial`, version 1. A checked binomial root construction supplies the complete stated finite root set. Required premises: Typed binomial certificate with exact order, leading coefficient, root selections and complete zero or nonzero radicand evidence. Standing: Lemma; instances are CAS-checked.

**Assumption (Primitive root.isolate)** · `assum:cas:primitive-root-isolate`

Formal primitive `root.isolate`, version 1. The represented isolation schema would certify exact Real root intervals and their order. Required premises: Reserved typed isolation evidence; no application is accepted because this schema has no executable checker. Standing: Hypothesis; every undischarged use remains conditional.

**Theorem (Primitive root.select)** · `thm:cas:primitive-root-select`

Formal primitive `root.select`, version 1. Exact selection refinement preserves a root with checked existence and its defining relation. Required premises: Typed refinement certificate with original root selection, existence, coefficient relation and every required sign or compatibility premise. Standing: Lemma; instances are CAS-checked.

**Rule (Finite formal-series objects)** · `rule:cas:series-object-arithmetic`

`SeriesObject` retains the complete coefficient interpretation, rational centre, declared Real coordinate, binder scope, context, positive order and exact coefficient vector. Order n means congruence modulo hⁿ, including all trailing zero coefficients. The executable interpretation is Q. `Statement::Series` uses result tag 0 for `ObjectCongruence` and tag 1 for `CoefficientValue`; neither result is a source-function equality or a side germ. The bounded executable subset registers `series.truncate@1`, `series.add@1`, `series.scale@1`, `series.mul@1`, `series.coefficient@1`, `series.derive@1`, `series.integrate@1`, `series.compose@1` and `series.reciprocal@1` for object form 0 with rational coefficients and rational centres. `series.source@1` additionally admits `SineOrigin`, `CosineOrigin` and `ArctangentOrigin` for the exact declared coordinate at centre zero. Truncate admits polynomial seed form 2 at rational centres. Lifted form 1 admits source Truncate, Add/Sub, Scale/Neg, product Mul, Reciprocal and Quotient, with the closed ordered source/object/ordinary-domain premises on one identical context admissible region. The other source laws and source-lifted composition remain outstanding obligations of the source-correspondence row; this subset does not complete that row. All other source forms remain unavailable. Source calculus, centre changes, compositional inverses and both germ bridges remain unavailable.

`series.residual@1` admits `EvaluatedResidual` at mode 11, result 3, stage byte `0` and logical weight 8. Eight is a logical price, not an execution estimate. The original differential polynomial is interpreted in Q[X,Y₀,…,Yᵣ], with p⁰=1, at one checked Source or object Compose subject. `StrictReal` leaves 0⁰ undefined. The complete original syntax fixes r and m=n−r. Every coefficient, including zeros and duplicate equations, belongs to the derived problem. `Cas::check_evaluated_residual` atomically checks the computation and optionally supplied Member or exact-linear evidence. Member certifies the complete derived coefficient predicate on C.admissible under the retained conditions; a nonzero computed residual is successful computation. Neither definedness nor scalar or source correspondence for the original expression follows, including at zero-power nodes. `Cas::replay_evaluated_residual` compares the solving root and then its direct residual against two independent expectations. `SymbolicResidual`, `SpecializedResidual`, coefficient discovery, initial-data equations, automatic linear production, free-family coverage and source correspondence remain outstanding.

`Cas::compute_series` constructs finite candidates and calls the independent checker; supplied candidates use ordinary `Cas::check_proof`. Addition and multiplication record an explicit common order, defaulting to the minimum original order. Each higher-order input requires its ordered checked truncation proof. Scale consumes exactly one ordinary `PredicateFact(Defined(s))` on the complete original context at slot zero. `case.domain` proves this fact for the exact rational constant without an undischarged assumption. Every premise condition survives. False arithmetic and mismatched metadata are invalid evidence; `InvalidCode::SeriesUnsupported` identifies unavailable series capability, preserving Unresolved at request completion.

`series.reciprocal@1` checks a named same-positive-order unit contract with zero ordinary slots: p₀ is nonzero, p₀q₀=1, and all t=n(n+1)/2 ordered convolution pairs sum to δₖ₀. The supplied constant, inverse, operands, products and partial sums are independently checked, including every zero row. A Mul proof against the identity object is also mathematical unit evidence; the dedicated schema provides this named contract, its typed source premise and its specific nonunit outcome. `SeriesNonunitConstant` is Refused, with owned zero evidence at index 0; it is tested before inspecting any supplied inverse. Wrong or missing source guards remain invalid evidence. Arithmetic-phase coefficient reads are 2+2t (4, 22 and 44 at n=1,4,6), excluding admission and publication reads. Triangular arithmetic, the u32 wire count and allocation capacity are checked before allocation. Explicit Truncate is required for precision changes.

The reciprocal source clause authenticates exactly Div(1,G), with four ordered slots: Source(G,P), Reciprocal(P,Q), NonZero(G) on D, and Defined(Div(1,G)) on D. Quotient authenticates exactly Div(F,G) with six slots: Source(F,A), Source(G,P), that exact reciprocal Source, Mul(A,Q,T) at the common order, NonZero(G), and Defined(Div(F,G)). Conditions survive both joins. A formal unit does not prove a denominator is nonzero on D: 1−x is a formal unit at zero but vanishes at x=1. Nonempty admitted scopes are retained. Object reciprocal uses (7,0), source reciprocal (7,1,0), and quotient (3,1,1); fixed statement payloads are 11/16/16 bytes, and an empty source certificate is 15 bytes. Mode 6 and the other reserved grammar remain unavailable.

`series.derive@1` requires input order n at least two and output order exactly n−1. It reconstructs qⱼ = (j+1)cⱼ₊₁ and consumes no ordinary proof slots. An order-one input returns `InvalidCode::SeriesUnsupported` for unavailable precision. `series.integrate@1` requires output order exactly n+1, exact rational C independent of the coordinate, q₀ = C and qⱼ₊₁ = cⱼv. Its one ordinary slot is checked `PredicateFact(Defined(C))` through `case.domain`. Every row reconstructs d = j+1, verifies dv = 1 in Q and checks the coefficient product, including zero rows. These in-certificate unit rows satisfy checked-inverse evidence without a scalar-unit schema. Coordinate-dependent constants are malformed scope; Pi is well-formed unavailable rational capability. All field, centre, declaration, scope and context metadata must match exactly. Explicit restriction precedes calculus; coefficient round trips supply no source theorem.

`Cas::expand_series_source` produces untrusted candidates; `Cas::check_series_source` independently checks supplied source rows. Each origin retains exact ordinary `PredicateFact(Defined(source))` on D, with the `trig.defined@1` dependency from the original coordinate in the origin fixtures. Sine and cosine retain both complete vectors and check their initial pair, every integer inverse and both signed recurrence equations. Arctangent checks every even zero and the independent signed odd reciprocal. These are instances of registered formal source laws, not correspondence inferred from differential identities or samples. Polynomial seeds traverse every original operand and compute the entire centred polynomial before truncation; strict exponent zero, cancellation and zero multiplication cannot hide unsupported children. Source proofs retain exact original syntax, context, D, qualified hypotheses and residuals. No numerical enclosure or analytic remainder is supplied.

Source statements encode mode, form and a mode-specific clause selector, followed by the original-source reference, D reference, result tag 2 and output-object reference. Direct mode 10 uses source-law selectors 3/4/5. Seed form 2 uses selector 0. Lifted Truncate, Reciprocal and product Mul use selector 0; Quotient uses mode 3, form 1, selector 1; Add/Sub use 0/1; `ScaleLeft`/`ScaleRight`/`Neg` use 0/1/2. These finite-clause selectors do not enable the reserved mode-10 source laws. Every clause also reconstructs the original operator and ordered children independently.

Every source premise path checks typed arity before sizing or copying. Production prepays and retains workspace 4n·(`ComponentBits`/4+512), plus the encoded nonempty-scope allowance, beside the sum of the dynamic application payloads of every ordered slot. Repeated references count separately. Complete polynomial vectors independently prepay and reserve count·(`ComponentBits`/4+128); full intermediate degrees remain charged even when the requested output is small. Integer embeddings use the existing 16-Work schedule; exact rational copies, comparisons and arithmetic charge separately. Checking charges one entry per selected coefficient or arctangent coefficient and two entries per paired transition. Supplied evidence reserves four times its encoded size plus 256 bytes per coefficient, companion or unit row. Aggregate premise ownership remains held through nested checking and publication in direct checking, production, source-specific supplied steps and portable replay.

**Table (Exact source complete operations)** · `tab:cas:series-source-resource-pins`

|Hand source fixture|Checking Work|Fresh production Work|Fresh replay Work|
|-------------------|-------------|---------------------|-----------------|
|Sine origin, order six|114,279|180,849|1,435|
|Cosine origin, order six|114,279|180,849|1,435|
|Arctangent origin, order six|85,931|139,256|1,320|
|Polynomial x²+2x+1 at a=2, order six|121,722|198,414|1,755|
|Lifted sine plus cosine, order four|207,388|233,846|1,853|
|Lifted sine times sine, order four|195,648|224,937|2,879|

These complete source operations include 37 prior Work and 113 retained caller bytes. The full literal tables separately pin checking, fresh production, retained production, export and fresh replay across eighteen existing budget dimensions, including successful N and one-unit-short refusal prefixes with canonical rollback (`test:integration:series-source-complete-resource-boundaries`). Origin and seed production starts without output syntax; lifted production consumes the already checked matching object computation. The independent goldens and complete-operation replay controls use receivers containing only syntax and independently constructed expectations. Cold and retained admission of the order-six sine representative has a separate complete boundary control (`test:integration:series-source-object-admission`). Independent origin, seed, lifted-sum and repeated-source product goldens retain their mixed ordinary/series closure; self-export is a separate control (`test:integration:series-source-independent-goldens`), (`test:integration:series-source-lifted-independent-goldens`).

The graph owns the immutable objects and checked anonymous series judgments. Portable records 38–41 retain the objects, statements, certificates and checked conclusions in schema 1, Logic layer, without a distribution space. Certificate modes 0–4 encode truncation, addition, scaling, convolution and extraction; reserved modes 8/9 encode derivation/integration. Compose mode 5, reciprocal mode 7 and evaluated-residual mode 11/result 3/stage tag 0 are supported. Mode 6 and residual stage tags 1/2 remain unavailable. Mode 10 form 0 admits only selectors 3/4/5 and source result tag 2; selectors 0/1/2/6 and result tag 3 refuse. Both calculus modes use form 0 and result tag 0; generic grammar still refuses internal series discriminators. Ordinary witnesses, exact expected-claim replay and complete mixed dependency closure apply; no parallel receipt grants authority. Independent hand-authored scale, derivative and integral golden witnesses pin records 38–41; integration retains the ordinary checked definedness dependency. Self-export is a separate control.

Existing `JetOrder` bounds n−1 for an object of order n; an integral output consumes n. `JetEntries` bounds coefficient and arithmetic-row inventories. `ComponentBits` and `IntermediateBits` bound exact arithmetic. Work is prepaid before entry copies, scope copies and arithmetic; simultaneous candidates and partial sums reserve temporary payload. Calculus production prepays 96 Work per output row plus its existing scope-copy schedule, reserves the simultaneous row/literal vectors, and charges rational copies and arithmetic separately. Each reconstructed integer embedding prepays 16 Work and checks both component and intermediate bit ceilings before construction. Checking charges one Work per row plus each independent comparison and arithmetic operation. Integration rejects extra slots before dynamic payload sizing and retains the one ordinary application payload beside candidate and nested checking/publication scratch with `with_retained_payload`. No order constant, budget dimension or default limit is added. Composition admits every positive order, including one, at the minimum input order by default or an explicitly smaller common order. Higher-order inputs require ordered checked restrictions. The inner constant must be exactly zero; no unit-linear condition is imposed. The independent checker reconstructs the complete power seed, every convolution pair and every coefficient accumulation. `SeriesNonzeroConstant` maps to Refused and retains an independently owned exact rational coefficient with its historical input and index identity after rollback. Diagnostic identities contain logical IDs and a private shared refusal-attempt token, never lookup-capable Handles; distinct retained attempts remain distinguishable for the same retained object or matching logical IDs in different stores. Within one store, allocation high-water marks survive rollback, so later admissions cannot reuse discarded logical IDs. The attempt token is prepaid with the carrier; malformed zero witnesses remain Rule/Invalid, while unsupported fields and unavailable precision remain SeriesUnsupported/Unresolved. Refusal evidence prepays its copy and simultaneous payload and checks `OutputBytes`. Source certificates do not transfer to the result. The five primitive weights are respectively 2, 4, 4, 8 and 2 for truncation, addition, scaling, multiplication and extraction. Derivation and integration each have policy weight 4, matching scaling; these weights are not measured Work. Logical policy version 22 retains composition and reciprocal weights 8 and adds structural totality weight 1, preserving every existing weight.

**Table (Finite formal-series complete operations)** · `tab:cas:series-object-resource-pins`

|Hand fixture|Checking Work|Production Work|Fresh replay Work|Witness bytes|
|------------|-------------|---------------|-----------------|-------------|
|Truncate to order one|38|36,582|768|731|
|Add at order three|38|65,788|1,071|1,034|
|Scale by −1/2|39|78,260|1,279|1,242|
|Product at order three|38|107,289|1,344|1,307|
|Product at order two with restriction|39|98,576|1,432|1,395|
|First or last coefficient|38|33,431|740|703|
|Derive `[1,2,3]`|38|51,449|877|840|
|Derive `[7,0]`|38|38,046|680|643|
|Integrate `[2,6]`, C=1|39|73,378|1,176|1,139|
|Integrate `[1,−2,3]`, C=−1/2|39|86,610|1,282|1,245|
|Integrate `[0,0]`, C=0|39|67,243|972|935|
|Derive after explicit restriction to order two|38|39,607|66,607|695|

These complete-operation figures include 37 prior Work and 113 retained caller bytes. Production begins without output syntax; scale, integration and the order-two product retain their required checked premise. The restricted derivative retains its separately checked truncation before the measured calculus call. Enlarged integral-output admission is independently pinned in cold and retained stores (`test:integration:series-calculus-object-resource-boundaries`). The checking, production, retained-production, export and replay rows independently pin staged and retained graph resources, output, witness, depth, arithmetic, conditions, component/intermediate bits, order, entries, proof nodes and replay Work, with consumed prefixes and rollback at every positive N−1 boundary (`test:integration:series-checking-resource-boundaries`), (`test:integration:series-lifecycle-resource-boundaries`). Coordinate substitution separately pins 27,332 Work and 24,001 staged bytes, including the same prior usage (`test:integration:series-substitution-resource-boundaries`).

The integration reservation control uses one large ordinary premise with coefficients equal to one: enclosing reservation E=704, candidate workspace W=3,600 and premise payload P=4,408 bytes. The allowance B=8,711 leaves 8,007 effective bytes, so either individual allocation fits but W+P=8,008 refuses after 18,465 Work. Two supplied slots refuse after 257 Work before dynamic sizing. This is a one-slot control; the retained repeated-reference and two-premise controls separately establish aggregate ownership (`test:crate:series-integral-ordinary-premise-payload`), (`test:crate:series-live-premise-payload`), (`test:crate:series-repeated-portable-premise-payload`), (`test:crate:series-portable-aggregate-premise-payload`).

**Theorem (Primitive series.add)** · `thm:cas:primitive-series-add`

Formal primitive `series.add`, version 1. Coefficientwise addition checks every exact sum at the recorded common order. Lifted form 1 checks original Add or Sub on an identical domain. Required premises: Object form: ordered checked truncations for precisely the higher-order inputs. Lifted form: ordered source inputs, matching object computation and original-composite definedness; Sub also retains negative scaling of the right object. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive series.case-restrict)** · `thm:cas:primitive-series-case-restrict`

Formal primitive `series.case-restrict`, version 1. Checked side jets and exact polynomial remainders determine the stated finite series. Required premises: One jet per required approach, centre ownership when required, and exact polynomial remainder certificates. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive series.coefficient)** · `thm:cas:primitive-series-coefficient`

Formal primitive `series.coefficient`, version 1. Extraction checks the exact coefficient at the original bounded index. Only object form 0 executes under the version-one contract. Required premises: No ordered proof premises; the complete original object and exact coefficient value. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive series.compose)** · `thm:cas:primitive-series-compose`

Formal primitive `series.compose`, version 1. Exact composition of rational objects in an identical increment coordinate checks the zero inner constant and every finite power and accumulation. Only object form zero executes. Required premises: Ordered checked restrictions for each higher-order original input; complete zero witness, power seed, convolution rows and output accumulations. No source correspondence transfers. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive series.derive)** · `thm:cas:primitive-series-derive`

Formal primitive `series.derive`, version 1. Formal differentiation reconstructs every coefficient at exactly one smaller order. Available for Q objects with rational centres, object form 0 only; no source calculus. Required premises: No ordinary proof slots; complete ascending input, positive-integer multiplier and result rows. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive series.integrate)** · `thm:cas:primitive-series-integrate`

Formal primitive `series.integrate`, version 1. Formal integration checks the rational constant and every integer inverse at exactly one greater order. Available for Q objects with rational centres, object form 0 only; no source calculus. Required premises: Slot zero is an ordinary checked `PredicateFact` for Defined(C) on the complete input context. Finite integer-unit rows check d*v=1 in Q and retain every coefficient and condition. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive series.mul)** · `thm:cas:primitive-series-mul`

Formal primitive `series.mul`, version 1. Truncated multiplication checks every convolution pair and partial sum at the recorded common order. Lifted form 1 checks the original ordered product or quotient on an identical domain. Required premises: Object form: ordered checked truncations for precisely the higher-order inputs. Lifted product: ordered source inputs, matching object computation and original-composite definedness. Quotient: numerator source, denominator source, exact reciprocal source, matching same-order product, denominator `NonZero` and original-quotient Defined; all six ordered slots and their conditions survive. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive series.reciprocal)** · `thm:cas:primitive-series-reciprocal`

Formal primitive `series.reciprocal`, version 1. Same-order rational inversion checks the constant unit and every identity-convolution row. Lifted form 1 retains the exact original reciprocal and denominator domain. Required premises: Object form has zero proof slots. Source form has four ordered slots: denominator source, matching object reciprocal, `NonZero` denominator and Defined original reciprocal; all conditions survive. Standing: Lemma; instances are CAS-checked.

`SeriesOperation::Reciprocal` preserves the admitted scope and all coordinate metadata at the same positive order. Use Truncate for precision changes. The constant and inverse are checked rational fields; every triangular product row, including zeros, is reconstructed. Zero constant returns owned `SeriesNonunitConstant` evidence and is classified Refused; a false inverse or missing guard is invalid supplied evidence. Object mode 7/form 0, source (7,1,0) and quotient (3,1,1) extend `NRZCAS05`; mode 6 remains unavailable.

The derived `series.divide` recipe performs explicit restriction as needed, object reciprocal, source reciprocal, object multiplication and six-slot source quotient assembly. It adds no primitive, mode or wrapper. The quotient retains Source(F), Source(G), Source(Div(1,G)), Mul(A,Q,T), NonZero(G) and Defined(Div(F,G)) in that order, on the identical domain and at the common order. A formal unit does not imply source nonvanishing on the domain. Tangent is the original Div(Sine(x),Cosine(x)); no tangent origin or analytic derivative theorem is introduced.

**Theorem (Primitive series.residual)** · `thm:cas:primitive-series-residual`

Formal primitive `series.residual`, version 1. The original differential polynomial evaluated at the checked finite subject has the retained residual coefficients through order n-r, and the retained problem consists exactly of those coefficient equations. Required premises: One exact Source/Compose fact, complete finite trace, common closed Real/Q frame and exact derived problem. Polynomial powers use p^0=1; no strict definedness or source correspondence follows. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive series.scale)** · `thm:cas:primitive-series-scale`

Formal primitive `series.scale`, version 1. Exact scalar multiplication checks every coefficient product without changing order. Lifted form 1 checks original left/right rational scaling or Neg on an identical domain. Required premises: Object form: ordinary checked Defined(s) on the complete context. Lifted form: original nonscalar source, matching object scale and original-composite definedness; all conditions survive. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive series.source)** · `thm:cas:primitive-series-source`

Formal primitive `series.source`, version 1. Registered `SineOrigin`, `CosineOrigin` and `ArctangentOrigin` laws establish exact rational `SourceCongruence` at centre zero. Other source laws and source-lifted composition remain outstanding obligations of the source-correspondence row. Required premises: One exact ordinary PredicateFact(Defined(source)) on the identical context admissible region; complete paired trigonometric vectors or arctangent coefficients and independently checked integer units. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive series.truncate)** · `thm:cas:primitive-series-truncate`

Formal primitive `series.truncate`, version 1. Restriction compares every retained coefficient and the complete increment-ring metadata. Lifted form 1 preserves the original source and domain; seed form 2 checks complete centred polynomial expansion. Required premises: Object form has no proof slots. Lifted form retains source and matching object restriction. Seed form retains exact original-polynomial definedness and checks the complete expansion before truncation. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive solve.family)** · `thm:cas:primitive-solve-family`

Formal primitive `solve.family`, version 1. Exact parameter images with checked domains and complete branches cover the original family relation. Required premises: Typed family certificate with universal substitution, exact maps, parameter domains, original predicate and complete coverage evidence. Standing: Lemma; instances are CAS-checked.

**Assumption (Primitive solve.local-branch)** · `assum:cas:primitive-solve-local-branch`

Formal primitive `solve.local-branch`, version 1. The represented implicit-function schema would certify a local solution branch under its regularity hypotheses. Required premises: Reserved typed branch and regularity evidence; no application is accepted because this schema has no executable checker. Standing: Hypothesis; every undischarged use remains conditional.

**Theorem (Primitive solve.member)** · `thm:cas:primitive-solve-member`

Formal primitive `solve.member`, version 1. A substituted tuple belongs to the original solution set when its predicate, domain and original divisors hold. Required premises: Typed membership certificate with ordered tuple, original predicate and domain evidence, selected-root existence and every divisor requirement. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive solve.multiplicity)** · `thm:cas:primitive-solve-multiplicity`

Formal primitive `solve.multiplicity`, version 1. The first nonzero derivative order at a root determines its polynomial multiplicity. Required premises: Typed derivative-multiplicity certificate with exact membership and every derivative through the first nonzero order. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive solve.product)** · `thm:cas:primitive-solve-product`

Formal primitive `solve.product`, version 1. A complete polynomial factor identity and checked root memberships exhaust the admissible roots. Required premises: Typed product certificate with every positive-multiplicity factor, original divisor inventory and exact exclusion evidence for discarded roots. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive solve.split)** · `thm:cas:primitive-solve-split`

Formal primitive `solve.split`, version 2. A total predicate partition or checked empty region yields complete regional solution coverage. Required premises: Typed split certificate with definedness and complete branch evidence, or the exact checked empty-region premise. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive solve.substitute)** · `thm:cas:primitive-solve-substitute`

Formal primitive `solve.substitute`, version 1. Checked inverse coordinate maps transport membership and complete solution coverage. Required premises: Typed transport certificate with both map directions, inverse compositions, strict domains and original solution evidence. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive sum.case-split)** · `thm:cas:primitive-sum-case-split`

Formal primitive `sum.case-split`, version 1. A complete finite inclusive integer partition sums to the checked forward-difference endpoint expression. Required premises: No ordered proof premises; complete range cover, exact forward differences and endpoint certificates. Standing: Lemma; instances are CAS-checked.

`Cas::trig_special_value` consumes an original closed trigonometric expression and ordered checked proof handles. Sine and cosine require one half-Pi witness; arctangent requires original definedness followed by equality to exactly zero or one. The four laws use ordinary equality statements and empty certificates. Their checkers independently reconstruct the output and preserve every premise condition. Exact Euclidean division handles arbitrary-size signed integers. Valid unrecognized inputs return no special value. The current logical policy is version 28; the 55 hypothesis kinds already classify these premise and conclusion forms. Conditional support is a checked statement and cannot be introduced as a free hypothesis.

`Cas::trig_parity` takes the original closed node `f(u)` and its checked operand guard. It returns `f(-u) = -f(u)` for sine and arctangent, and `f(-u) = f(u)` for cosine. Both applications use the same closed totality reconstruction; checked negation preserves the original domain. Output scope copies are prepaid and retained through admission. Every original hypothesis and residual survives. The equalities use the existing empty-certificate form.

**Theorem (Primitive trig.atan-odd)** · `thm:cas:primitive-trig-atan-odd`

Formal primitive `trig.atan-odd`, version 1. Arctangent at the negated original Real operand equals the negation of its value at that operand. Required premises: One ordered original `DomainGuard`; both sides retain the same operand identity, context, declaration frame and scope, with checked negation and registered trigonometric totality. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.atan-one)** · `thm:cas:primitive-trig-atan-one`

Formal primitive `trig.atan-one`, version 1. Arctangent of the original Real operand equals the exact named Pi times one quarter. Required premises: Ordered original `DomainGuard` and Equality to exactly one in the identical context and domain; every original condition remains attached. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.atan-zero)** · `thm:cas:primitive-trig-atan-zero`

Formal primitive `trig.atan-zero`, version 1. Arctangent of the original Real operand equals exact rational zero. Required premises: Ordered original `DomainGuard` and Equality to exactly zero in the identical context and domain; every original condition remains attached. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.cos-even)** · `thm:cas:primitive-trig-cos-even`

Formal primitive `trig.cos-even`, version 1. Cosine at the negated original Real operand equals its value at that operand. Required premises: One ordered original `DomainGuard`; both sides retain the same operand identity, context, declaration frame and scope, with checked negation and registered trigonometric totality. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.cos-half-pi)** · `thm:cas:primitive-trig-cos-half-pi`

Formal primitive `trig.cos-half-pi`, version 1. Cosine of the original Real operand equals 1, 0, -1 or 0 at Euclidean integer residues 0, 1, 2 or 3 modulo four. Required premises: One checked original half-Pi witness in the identical context and domain; exact arbitrary-precision residue recomputation retains every original condition. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.defined)** · `thm:cas:primitive-trig-defined`

Formal primitive `trig.defined`, version 1. A closed Real sine, cosine or arctangent is defined throughout the exact region of its original defined operand. Required premises: One ordered original `DomainGuard` in the identical context, scope and domain; every original child obligation remains attached. Standing: Lemma; instances are CAS-checked.

`Cas::trig_defined` constructs this ordinary Defined predicate from an original closed node and its checked operand guard. Ordinary coverage requests peel a consecutive chain of closed trigonometric operators, cite this law for each node in that chain, and hand the remaining operand to the existing case-domain machinery. Unsupported operators and malformed joins refuse; every original hypothesis and residual remains attached. Predicate scope copies are prepaid and retained through admission. Scalar equality endpoint checking continues to require definedness evidence.

**Theorem (Primitive trig.half-pi-symbolic)** · `thm:cas:primitive-trig-half-pi-symbolic`

Formal primitive `trig.half-pi-symbolic`, version 1. The original Real operand equals Pi times half the embedded symbolic Integer throughout the complete family frame. Required premises: Ordered Integer definedness, original Real definedness and exact original equality in one frame; the checker replays the `IntegerEmbed` syntax and retains all conditions. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.half-pi-witness)** · `thm:cas:primitive-trig-half-pi-witness`

Formal primitive `trig.half-pi-witness`, version 1. The original Real operand equals the exact named Pi times half its retained concrete integer. The coefficient check accepts literal Mul(Pi, q) operand order; producers reach other spellings through checked equality. Required premises: Ordered original definedness and checked equality in the identical context and domain, retaining every original divisor guard; canonical integer payload and exact repeated statement. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.periodic)** · `thm:cas:primitive-trig-periodic`

Formal primitive `trig.periodic`, version 1. Both original circular values are unchanged by an exactly certified full turn on the complete Integer family. Required premises: Original definedness, symbolic half-Pi, original sum equality and fixed zero-residue witness, all in one frame. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.phase-argument)** · `thm:cas:primitive-trig-phase-argument`

Formal primitive `trig.phase-argument`, version 1. A checked nonzero original Real pair or Complex target has one owned principal inverse in (-Pi,Pi], with cosine and sine equal to its components divided by the positive normalization. Required premises: original component Defined theorems, positive normalization and its exact square equation, complete ordered chart signs, Cover, Subset and pairwise Disjoint theorems. The negative real axis owns positive Pi. Standing: Lemma; instances are CAS-checked.

`Cas::trig_phase_argument` retains the source variant, target projections, normalization, exact chart regions and ordered proof roots. A native chart interval or conditional arctangent tail cannot create this original statement. Portable replay checks the complete claim in a fresh store.

**Theorem (Primitive trig.pythagorean)** · `thm:cas:primitive-trig-pythagorean`

Formal primitive `trig.pythagorean`, version 1. One original Real argument has an exact unit-coefficient sum of its sine and cosine squares equal to rational one on its original defined domain. Required premises: One ordered original `DomainGuard` on the exact source region; both closed nodes share its original operand and retain all conditions. Standing: Lemma; instances are CAS-checked.

`Cas::trig_joint` produces a checked `Equality` with `DefinedAndEqual` on the original domain. The checker reconstructs the same Real operand under both closed nodes, exact exponent-two squares, their ordered unit-coefficient sum, and rational one. Sine, cosine, positive integer powers and addition are total on their defined Real operands, so the original guard supplies the complete domain. This symbolic identity grants no numerical reduction or enclosure authority. A joint waveform result also needs the sine and cosine chain rules of the trigonometric design before it can use derivatives; those rules are not yet registered.

**Theorem (Primitive trig.quadrant-cover)** · `thm:cas:primitive-trig-quadrant-cover`

Formal primitive `trig.quadrant-cover`, version 1. Both circular values have the exact swap and sign on every guarded residue alternative. Required premises: Original definedness, symbolic half-Pi, original sum equality and complete checked residue cover, replayed edge by edge. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.quadrant-fixed)** · `thm:cas:primitive-trig-quadrant-fixed`

Formal primitive `trig.quadrant-fixed`, version 1. Both circular values have the exact swap and sign for one certified fixed residue throughout the family. Required premises: Original definedness, symbolic half-Pi, original sum equality and fixed checked residue witness. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.reduction)** · `thm:cas:primitive-trig-reduction`

Formal primitive `trig.reduction`, version 1. Exact sine or cosine shift by a concrete integer multiple of half Pi. Required premises: Original definedness, checked integer half-Pi witness and original equality in one context and domain; Euclidean quotient and residue are checked anew. Standing: Lemma; instances are CAS-checked.

`Cas::trig_reduction` reconstructs the original argument as `base + shift` from a checked equality, uses the retained concrete integer witness for the shift, and publishes the appropriate sine or cosine equality with its checked sign. The checker recomputes `k=4q+r` with `0≤r<4` and carries every original condition. Symbolic families use the separate checked half-Pi and guarded quadrant statements above.

**Theorem (Primitive trig.sin-half-pi)** · `thm:cas:primitive-trig-sin-half-pi`

Formal primitive `trig.sin-half-pi`, version 1. Sine of the original Real operand equals 0, 1, 0 or -1 at Euclidean integer residues 0, 1, 2 or 3 modulo four. Required premises: One checked original half-Pi witness in the identical context and domain; exact arbitrary-precision residue recomputation retains every original condition. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.sin-odd)** · `thm:cas:primitive-trig-sin-odd`

Formal primitive `trig.sin-odd`, version 1. Sine at the negated original Real operand equals the negation of its value at that operand. Required premises: One ordered original `DomainGuard`; both sides retain the same operand identity, context, declaration frame and scope, with checked negation and registered trigonometric totality. Standing: Lemma; instances are CAS-checked.

**Theorem (Primitive trig.support)** · `thm:cas:primitive-trig-support`

Formal primitive `trig.support`, version 1. Complete critical-index covers conditional on an explicitly supplied finite rational support. Required premises: One original definedness premise; support membership remains a separate obligation for a consumer. Standing: Lemma; instances are CAS-checked.

`Cas::trig_support` checks finite rational interval components and complete sine/cosine critical-index covers using a separately checked outward Pi theorem. Open and closed endpoints are retained. The supplied support is an explicit premise of the statement: another support is another judgment. No consumer may use a conclusion for the original argument until bindings correspondence proves that argument lies in the supplied support. The theorem grants no numerical enclosure. The critical-index control is ´test:crate:trig-support-extrema-pi-oracle´.

**Theorem (Enclosure sine/cosine Taylor remainder)** · `thm:cas:enclosure-sincos-taylor`

Formal schema `enclosure.sincos-taylor`, version 1. For every defined Real r with abs(r)<=rho<1, the signed sine and cosine Taylor polynomials through degree m in r squared have absolute remainders bounded by the checked next-term rational tails. Required premises: A nonnegative rational rho below one, finite polynomial degree m, and rational upper bounds at least rho^(2m+3)/(2m+3)! for sine and rho^(2m+2)/(2m+2)! for cosine. The original reduction and native arithmetic remain separate premises. Standing: Lemma; instances are CAS-checked.

The checker recomputes both next terms with exact rational arithmetic and refuses an inward supplied bound. It charges one entry unit and every factor visit on the caller's cumulative Work ledger; rational arithmetic retains its own existing charges and limits. At degree one and rho=1/2, exact success spends 12,714 Work and the one-below limit retains a refused prefix of 12,682 (`test:unit:trig-taylor-remainder-boundaries`). The checked result is conditional analytic authority only: the existing original definedness, integer/quadrant and support laws bind the actual argument, while the scalar numerical schedule separately proves pi import and native rounding. This theorem neither turns a floating quadrant into exact integer evidence nor grants a whole-support numerical image by itself.

`check_sincos_native_width` independently replays the finite binary32 or binary64 transfer checkpoints of a supplied reduction and Taylor schedule, including coefficient divisions, outward rounding, possible quadrant swap and the final two-alternative hull. It checks the analytic tails separately and accepts only a width within the supplied component target (`test:unit:trig-native-width-replay-boundaries`).

Checked sine/cosine width and critical-row records report their direct retained heap allowance to the owner that keeps them. Their containing headers are counted by that owner.

**Theorem (Guarded phase arctangent remainder)** · `thm:cas:enclosure-phase-atan`

Formal schema `enclosure.phase-atan`, version 1. For a guarded Real ratio t with abs(t)<=T<=2, two positive-root half-angle reductions preserve principal arctangent and the signed polynomial of degree m has the checked absolute tail. Required premises: A nonnegative rational T at most two, a rational rho below one covering the twice-reduced magnitude, finite m, and a tail at least rho^(2m+3)/(2m+3). Original chart guards and native arithmetic remain separate. Standing: Lemma; instances are CAS-checked.

**Derived recipe `trig.atan-minus-one@1`.**

The named D recipe `trig.atan-minus-one@1` concludes arctangent(u) = −Pi/4 from the original Real operand's definedness guard and a checked `DefinedAndEqual` equality u = −1, with exact subject, context and domain joins. `Cas::trig_atan_minus_one` accepts the checked expansion whenever its guarded requirements admit lossless scalar conversion. The literal −1, Neg(1), the quotient −2/2, Add(−2,1) and the conditional input −1 + 0/x are supported; the conditional input retains NonZero(x) as a visible residual. A checked equality to another rational acquires no special value from this recipe. Its expansion uses equality congruence, the exact arithmetic join Neg(1) = −1, parity at one, `trig.atan-one@1`, negation congruence and equality transport. Local Defined(arctangent(·)) hypotheses retain the scalar endpoint obligations. Restricted `trig.defined@1` facts discharge those hypotheses at `ctx.close`; portable replay checks that close and every earlier link. Original assumptions and unresolved residuals remain attached. The recipe adds no primitive manifest entry or cost-policy version.

The recipe validates both premise handles as proofs before entering the scalar-view capability mapping; a function handle in either premise slot remains Invalid(Reference). Only `InvalidCode::ScalarTransportUnsupported` maps to `TrigRecipeOutcome::Unresolved` after rollback. The scalar view attributes that typed refusal to `scalar guarded-region transport`; diagnostic wording does not control classification. Other scalar-view faults, including the shared Invalid(UnsupportedFragment) at `scalar statement view`, remain invalid-input faults. Malformed original joins remain Invalid; spent resources retain their typed exhaustion. Unresolved is no negative mathematical conclusion.

Guarded scalar conversion preserves exact region identity without additional inspection. For a nonidentical region R and current admissible region M, it accepts only an anchored meet of M and whole ancestor admissible regions. Every crossed ordinary restriction edge reconstructs the canonical meet of its parent's admissible region and its retained restriction, with the same declaration frame, scope and ambient interpretation. Certified edges use the same checks. These edges prove M is contained in every accepted ancestor region; the exact M anchor proves the reverse inclusion for R, establishing R = M. A member that is merely an ancestor's restriction supplies no authority. Formal or lifted frames, projected regions, independent-root subset routes, foreign members and unanchored meets remain unsupported. Each retained inspection entry prepays 96 Work and reserves 96 logical staged bytes, with separate frame-visit and metadata-comparison charges. Proved requirements and unresolved residuals use the same conversion while retaining their distinct roles; source guarded tuples, qualified provenance and root witness bytes remain unchanged.

## Formal hypothesis kinds · `sec:cas:hypothesis-kinds`

`proof::HYPOTHESIS_SCHEMAS` names every `HypothesisKind` with an `assum` label. Exhaustive matches classify every `PremiseShape`, every predicate constructor and every outer typed statement. Exact arities remain in `PremiseShape::Exact` and `PremiseShape::AtLeast`; a kind never replaces an ordered slot or its original statement. Solving and distribution subtypes retain their full existing typed certificate contracts.

`HypothesisRef::qualified` pairs its exact frame and slot with the kind reconstructed from the retained predicate. Root slot zero is a predicate; local slot zero is the region-membership binder. A literal-zero equality has the declared-zero kind, while an arbitrary equality keeps the equality kind. Conjunctions and negations keep their original outer kind; inspection does not flatten or prove them. Foreign frames and absent slots refuse. `Cas::predicate_hypothesis_kind` and `Cas::statement_hypothesis_kind` inspect syntax without conferring truth.

Kinds are derived views of the existing qualified records, so no redundant kind tag is serialized or trusted. Inspection reads a bounded number of records, allocates no payload and charges no logical Work, like the existing direct graph accessors. No proof, replay or consumer pin changes. A kind describes an assumed premise shape; a checked instance can supply evidence for that shape without making its conclusion depend on a new assumption.

**Assumption (Hypothesis domain guard)** · `assum:cas:hyp-domain-guard`

Formal hypothesis `hyp.domain-guard`, version 1. The original operands are defined on the stated region. Required premises: Exact original operands, context, scope and region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis nonzero)** · `assum:cas:hyp-nonzero`

Formal hypothesis `hyp.nonzero`, version 1. The exact scalar subject is defined and nonzero. Required premises: Original subject and qualified containing region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis strict sign)** · `assum:cas:hyp-strict-sign`

Formal hypothesis `hyp.strict-sign`, version 1. The exact Real subject is strictly positive or strictly negative. Required premises: Original Real subject, stated sign and qualified containing region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis nonnegative)** · `assum:cas:hyp-nonnegative`

Formal hypothesis `hyp.nonnegative`, version 1. The exact Real subject is nonnegative. Required premises: Original Real subject and qualified containing region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis integer range)** · `assum:cas:hyp-integer-range`

Formal hypothesis `hyp.integer-range`, version 1. The exact integer belongs to the stated half-open interval. Required premises: Original integer expression and exact interval bounds. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis differentiable)** · `assum:cas:hyp-differentiable`

Formal hypothesis `hyp.differentiable`, version 1. The original function has the stated differentiability. Required premises: Exact function, coordinate, order and region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis equality)** · `assum:cas:hyp-equality`

Formal hypothesis `hyp.equality`, version 1. The two exact expressions agree under the stated definedness contract. Required premises: Original endpoints, context and domain with their definedness requirements. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis declared zero)** · `assum:cas:hyp-declared-zero`

Formal hypothesis `hyp.declared-zero`, version 1. The exact subject equals zero. Required premises: Original equality operands with an exact rational zero, or a scalar zero-sign conclusion, on the qualified region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis symmetric)** · `assum:cas:hyp-symmetric`

Formal hypothesis `hyp.symmetric`, version 1. The original matrix is symmetric. Required premises: Exact ordered matrix expression and declaration snapshot. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis conjunction)** · `assum:cas:hyp-conjunction`

Formal hypothesis `hyp.conjunction`, version 1. Every retained conjunct holds. Required premises: The complete original ordered predicate operands. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis disjunction)** · `assum:cas:hyp-disjunction`

Formal hypothesis `hyp.disjunction`, version 1. At least one retained disjunct holds. Required premises: The complete original ordered predicate operands. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis negation)** · `assum:cas:hyp-negation`

Formal hypothesis `hyp.negation`, version 1. The retained predicate is false. Required premises: The exact original predicate and its qualified region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis universal)** · `assum:cas:hyp-universal`

Formal hypothesis `hyp.universal`, version 1. The retained predicate holds for all values of its declared binders. Required premises: Exact binder sorts, body and outer scope. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis named)** · `assum:cas:hyp-named`

Formal hypothesis `hyp.named`, version 1. The explicitly named mathematical predicate is assumed true. Required premises: Exact predicate name, ordered arguments and introducing frame. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis boolean)** · `assum:cas:hyp-boolean`

Formal hypothesis `hyp.boolean`, version 1. The exact Boolean expression is defined and true. Required premises: Original Boolean expression, declaration snapshot and region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis region membership)** · `assum:cas:hyp-region-membership`

Formal hypothesis `hyp.region-membership`, version 1. Every point of the stated source region belongs to the exact containing region. Required premises: Exact source and containing regions, including the local membership binder when used. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis empty region)** · `assum:cas:hyp-empty-region`

Formal hypothesis `hyp.empty-region`, version 1. The stated region has no assignments under the retained conditions. Required premises: Exact region and complete qualified conditions. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis cover)** · `assum:cas:hyp-cover`

Formal hypothesis `hyp.cover`, version 1. Every point of the exact domain belongs to a retained cover member. Required premises: Complete exact domain and unordered member inventory. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis disjoint)** · `assum:cas:hyp-disjoint`

Formal hypothesis `hyp.disjoint`, version 1. The two exact regions have empty intersection. Required premises: Both original regions under the same qualified interpretation. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis constructor)** · `assum:cas:hyp-constructor`

Formal hypothesis `hyp.constructor`, version 1. The retained region satisfies its exact defining membership law. Required premises: Original region constructor and stated law. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis defined domain)** · `assum:cas:hyp-defined-domain`

Formal hypothesis `hyp.defined-domain`, version 1. The original function is defined on exactly the stated domain. Required premises: Original function and exact region, including every operand requirement. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis compatibility)** · `assum:cas:hyp-compatibility`

Formal hypothesis `hyp.compatibility`, version 1. The two original case associations agree in value and definedness on their overlap. Required premises: Exact associations and stated overlap region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis elaboration)** · `assum:cas:hyp-elaboration`

Formal hypothesis `hyp.elaboration`, version 1. The ordered source form elaborates to the stated native expression. Required premises: Complete source form, result and exact defined domain. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis incidence)** · `assum:cas:hyp-incidence`

Formal hypothesis `hyp.incidence`, version 1. The stated side of a boundary has the exact incident neighborhood. Required premises: Original region, boundary, oriented side and neighborhood. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis ownership)** · `assum:cas:hyp-ownership`

Formal hypothesis `hyp.ownership`, version 1. The exact function owns the stated point value or is absent there. Required premises: Original function, boundary and explicit presence or absence claim. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis derivative)** · `assum:cas:hyp-derivative`

Formal hypothesis `hyp.derivative`, version 1. The stated expression is the derivative of the original function on the exact domain. Required premises: Original function, derivative, declared coordinate and domain. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis jacobian)** · `assum:cas:hyp-jacobian`

Formal hypothesis `hyp.jacobian`, version 1. The ordered matrix contains the stated partial derivatives. Required premises: Original output column, matrix, ordered distinct coordinates and domain. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis square free)** · `assum:cas:hyp-square-free`

Formal hypothesis `hyp.square-free`, version 1. The displayed layers reconstruct the polynomial with their exact multiplicities. Required premises: Original polynomial, factors, declared variable, coefficient field and domain. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis jet)** · `assum:cas:hyp-jet`

Formal hypothesis `hyp.jet`, version 1. The original function has the stated oriented finite jet. Required premises: Exact region, boundary, side and ordered derivative values. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis jump)** · `assum:cas:hyp-jump`

Formal hypothesis `hyp.jump`, version 1. The stated value is the right trace minus the left trace at the exact boundary. Required premises: Original function, boundary, derivative order and both actual traces. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis boundary partition)** · `assum:cas:hyp-boundary-partition`

Formal hypothesis `hyp.boundary-partition`, version 1. The retained pieces form the stated complete finite boundary partition. Required premises: Complete selector pieces, point ownership and exact boundary inventory. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis case derivative)** · `assum:cas:hyp-case-derivative`

Formal hypothesis `hyp.case-derivative`, version 1. The case has the stated positive-order classical derivative. Required premises: Original case, coordinate, order, domain and boundary evidence. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis derivative at)** · `assum:cas:hyp-derivative-at`

Formal hypothesis `hyp.derivative-at`, version 1. The function has the stated classical derivative at its owned point. Required premises: Original function, point ownership and incident finite jets. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis derivative nonexistence)** · `assum:cas:hyp-derivative-nonexistence`

Formal hypothesis `hyp.derivative-nonexistence`, version 1. The stated finite obstruction excludes the point derivative. Required premises: Original function, owned point and exact nonexistence evidence. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis trace)** · `assum:cas:hyp-trace`

Formal hypothesis `hyp.trace`, version 1. The original function has the stated oriented trace. Required premises: Exact function, boundary, side, derivative order and value. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis solve evidence)** · `assum:cas:hyp-solve-evidence`

Formal hypothesis `hyp.solve-evidence`, version 1. The retained typed solution, coefficient, root, family or Real fact holds. Required premises: The complete solving statement and ordered evidence selected by its certificate subtype and mode. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis distribution evidence)** · `assum:cas:hyp-distribution-evidence`

Formal hypothesis `hyp.distribution-evidence`, version 1. The retained distribution or analytic fact holds in its exact declared space. Required premises: The complete typed statement and ordered evidence selected by its closed mode. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis boundary evidence)** · `assum:cas:hyp-boundary-evidence`

Formal hypothesis `hyp.boundary-evidence`, version 1. The retained boundary-calculus facts hold with their exact oriented roles. Required premises: Exactly the ordered premises consumed by the closed boundary mode. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis case evidence)** · `assum:cas:hyp-case-evidence`

Formal hypothesis `hyp.case-evidence`, version 1. The retained case facts hold on their exact regions. Required premises: Exactly the ordered premises consumed by the closed case mode. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis exact premises)** · `assum:cas:hyp-exact-premises`

Formal hypothesis `hyp.exact-premises`, version 1. Every member of the exact ordered premise sequence holds. Required premises: Exactly the arity stored in the associated premise shape; each slot retains its typed statement and conditions. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis discharge premises)** · `assum:cas:hyp-discharge-premises`

Formal hypothesis `hyp.discharge-premises`, version 1. The fixed premise prefix and every explicitly consumed discharge fact hold. Required premises: The minimum prefix arity stored in the associated premise shape, followed only by consumed evidence. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis jacobian cells)** · `assum:cas:hyp-jacobian-cells`

Formal hypothesis `hyp.jacobian-cells`, version 1. Every ordered output and coordinate cell has its required derivative fact. Required premises: One derivative premise for every cell, with the original row and coordinate order. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis nonpositive)** · `assum:cas:hyp-nonpositive`

Formal hypothesis `hyp.nonpositive`, version 1. The exact Real subject is nonpositive. Required premises: Original Real subject and qualified containing region. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis germ evidence)** · `assum:cas:hyp-germ-evidence`

Formal hypothesis `hyp.germ-evidence`, version 1. The original function has the stated finite limit or series on its exact approach. Required premises: Exact function, boundary, approach, mode and finite coefficients or limit. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Hypothesis split evidence)** · `assum:cas:hyp-split-evidence`

Formal hypothesis `hyp.split-evidence`, version 1. The original function has the stated finite integral or sum. Required premises: Exact function, domain or inclusive integer range and endpoint value. Standing: Hypothesis; every undischarged use remains conditional.

## Checked proof citations · `sec:cas:proof-citations`

`Cas::proof_citations(witness.proof(),budget)` lists every reachable checked application once in local child-before-parent admission order. Each `ProofCitation` exposes the actual primitive and its `formal_schema`, the ordered direct premise handles and formal kinds, the complete qualified assumption closure retained by that application, and every open residual kind. A shared earlier proof has one list entry and retains all its incoming premise edges. Inline checks inside a certificate remain part of their owning primitive's contract.

The query authenticates the proof handle and reads graph-owned applications. It never trusts a caller-supplied primitive, recomputes a theorem, clones a certificate or publishes a record. Scalar and native applications use the same citation interface. Metadata copies grant no proof authority. Frame closure can replace a local assumption by an open residual; both collections must be empty before a consumer treats a conclusion as independent of assumptions. A proved premise's kind describes its mathematical shape and does not itself add an assumption.

Extraction visits only reachable proof edges. It prepays each visited-set scan, one Work per edge or inspected metadata item, the square of the reachable-node count for sorting, scalar root-frame visits and full provenance-key comparisons. Every reserved vector element adds its byte size to Work and to a conservative simultaneous staged/output reservation that includes traversal scratch. Caller and store ceilings intersect without resetting prior Work; refusals leave the graph unchanged. Primitive versions, checker behavior, witness bytes and existing construction/replay pins are unchanged.

## Formal standing and retained assumptions · `sec:cas:formal-standing`

Every `LemmaSchema` records `Standing::Lemma` with `LemmaProvenance`, or `Standing::Hypothesis`. Executable primitive and emptiness schemas and anonymous lemma reuse have CAS-checked instance provenance. Hypothesis kinds and unavailable primitive schemas remain assumed. The external-certificate provenance form retains a citation and its verification origin, but no register entry uses it and no external certificate reader or checker authority is added.

`VerifiedWitness::is_unconditional` is true only when both the qualified used-hypothesis closure and the guarded residual set are empty. `is_discharged` retains its narrower meaning of no residuals. A theorem can therefore be discharged and still depend on an assumed strict sign. These queries preserve the theorem's exact stated region and make no consistency claim. Direct checked premise kinds are shapes of already proved facts; their assumption labels do not create new assumptions.

The existing checker composes complete qualified frame/slot sets, and local-frame closure either consumes exact discharge evidence or retains a guarded residual. Kind labels are reconstructed from those exact records. Composition tests keep both distinct hypothesis labels, fresh replay keeps them, and an expected claim that drops their context refuses. Metadata cannot erase a condition or turn an assumption into a theorem.

## Regional hypothesis discharge · `sec:cas:regional-discharge`

The mixed quadratic family's unspecialized Real parameter supplies a bounded discharge fixture. A `real.sign@1` theorem proves positivity on its original guarded covering region with `0<r<3`. The local use lies in the exact meet with `1<r<2`. `region.construct@1` checks containment from the retained region constructors, `ctx.weaken@1` restricts the covering theorem, and `ctx.close@1` consumes the exact parent-frame predicate theorem to discharge the local strict-sign hypothesis. The final witness has neither used assumptions nor residuals; its bounded region remains part of the claim.

The citation list retains the earlier assumed use and every covering, containment and closure step. Omitting the discharge proof leaves a guarded residual. Replacing the contained region by the original ambient region refuses, and replay against a widened expected region refuses. This fixture uses existing checkers and ordinary witness bytes. A future external bounded theorem would additionally need its cited certificate independently admitted by an explicit checker; documentary provenance alone never discharges a hypothesis.

## Exact constant preparation costs · `sec:cas:constant-preparation-costs`

**Definition (Closed constant admission)** · `def:cas:constant-preparation`

`ExactConstant::from_expression` checks every reached original operand, finite-real divisor domains, exact normalization equality and the normalized sign before retaining a closed value (`rule:cas:decision-enclosure-replay`). The ordinary route reconstructs this evidence on every call, even in the same source store; `PositiveConstant` witnesses only the strict positivity established by those checks (`test:integration:constant-positivity-is-checked`).

**Example (Repeated two-pi preparation)** · `ex:cas:constant-two-pi-costs`

For the direct original `2*Pi`, admission costs 27,998 Work, polynomial normalization alone 6,509, multiplication of the retained value by one 37,179, and addition of zero 38,338. Each second operation costs exactly the first again on a cumulative ledger; these are separate operations, not additive stages of admission (`test:unit:constant-preparation-costs`).

**Example (Repeated pi preparation)** · `ex:cas:constant-pi-costs`

For the original `Pi`, admission costs 10,932 Work, polynomial normalization alone 3,343, multiplication by one 18,685, and addition of zero 19,844, each unchanged on repetition (`test:unit:constant-preparation-costs`).

**Example (Repeated rational preparation)** · `ex:cas:constant-rational-costs`

For the original rational `3/7`, admission costs 6,763 Work, polynomial normalization alone 2,570, multiplication by one 544, and addition of zero 448, each unchanged on repetition (`test:unit:constant-preparation-costs`).

**Example (Repeated unit-scale preparation)** · `ex:cas:constant-unit-costs`

For the literal unit scale one, admission costs 6,475 Work, polynomial normalization alone 2,474, multiplication by one 448, and addition of zero 384, each unchanged on repetition (`test:unit:constant-preparation-costs`).

**Example (Repeated zero-origin preparation)** · `ex:cas:constant-zero-costs`

For the literal zero origin, admission costs 3,978 Work, polynomial normalization alone 1,532, multiplication by one 448, and addition of zero 384, each unchanged on repetition. The five fixtures pin every operation at literal N and N−1 Work without changing any existing default (`test:unit:constant-preparation-costs`).

**Rule (Square-root grammar boundary)** · `rule:cas:constant-square-root-boundary`

`GeneralPower(StrictReal)` with literal exponent `1/2` requires strict positivity of the original radicand before normalization and a radicand in the rational or Pi monomial fragment of (`rule:cas:constant-square-root-pi`). Zero and negative radicands refuse as `RefutedDomain`; an unproved sign refuses as `PendingPremise` (`test:integration:constant-square-root-refusals`). Other branches and exponents remain unsupported, as do other named radicands such as `E` and general nested-radical denesting (`test:integration:constant-square-root-fragment`), (`test:integration:constant-square-root-nested-boundary`), (`def:cas:constant-preparation`).

## Anonymous retained judgments · `sec:cas:anonymous-retained-judgments`

**Definition (Anonymous judgment nodes)** · `def:cas:anonymous-judgment-node`

An anonymous retained lemma is a checked graph node identified by its complete canonical statement, rather than a caller-assigned name. Its statement fixes the relation, original declarations and context, stratum, ordered premises, representation and checker revision under (`rule:cas:lemma-cache-key`). The graph owns its checked payload; a consumer reaches that payload through a typed checked-evidence edge. A structural index contains canonical keys and node identifiers only, never a second checked-result store. The exhaustive `AnonymousLemma` register determines the graph-owned kinds: it currently includes (`def:cas:constant-cache`), (`def:cas:scalar-record-cache`), (`def:cas:pi-bound-cache`), (`rule:cas:enclosure-retention`), (`rule:cas:series-object-arithmetic`), (`rule:cas:prepared-expm1-resources`), (`rule:cas:lc-positive-root-receipt`) and (`rule:cas:lc-source-substitution-indexed-retention`). Adding a kind must extend its payload, encoding, publication and rollback dispatch; no fixed kind count defines the account. Caller-owned portable retention has its separate lifetime and account under (`rule:cas:lemma-cache-lifetime`) and (`rule:cas:lemma-cache-accounting`).

**Rule (Anonymous judgment identities)** · `rule:cas:anonymous-judgment-key`

The complete canonical key begins with a disjoint judgment-kind tag identifying its registered formal schema name, followed by its semantic version and every statement field in canonical order. Canonically interned original expression and context references identify their complete immutable dependency closures only within the authenticated source store and rollback generation, as required by (`rule:cas:constant-cache-key`); scalar inventories retain the full bytes of (`rule:cas:scalar-record-cache-key`), and Machin instances retain every field of (`rule:cas:pi-bound-cache-key`). Equal payload bytes of different kinds cannot identify one node. Constants, LC root judgments and indexed source substitutions use the canonical interning index; scalar inventories and Machin certificates use their ordered kind-specific indexes. Enclosure request lookup scans graph identities for a matching request prefix, prepaying the requested prefix length plus one before authenticating its retained receipt under (`rule:cas:enclosure-retention`). Complete equality still resolves an indexed key; no index substitutes for checked authority. A schema name identifies the lemma family and never substitutes for its instance key under (`def:cas:anonymous-judgment-node`).

**Rule (Checked evidence and formal premises)** · `rule:cas:anonymous-judgment-evidence`

Each node cites its formal lemma by `name@version` and records each hypothesis by formal kind. Closed constant admission retains the original finite-real domain and normalization evidence of (`def:cas:constant-preparation`); scalar inventory meaning retains the ordered record dependencies and original scope of (`rule:cas:scalar-kernel-certificate`); Machin checking cites (`thm:cas:constant-pi-machin-bounds`). Only the corresponding independent checker may create a node or a checked-evidence edge. An index hit authenticates that edge and its complete statement before borrowing the payload, following (`rule:cas:anonymous-judgment-key`). Inline derived identities may borrow such an edge without becoming separately retained judgments under (`rule:cas:constant-cache-identities`).

**Rule (Anonymous judgment transactions)** · `rule:cas:anonymous-judgment-rollback`

Publication uses the graph transaction boundary: if admission, output copying or an enclosing operation refuses, every judgment and evidence edge added by that operation disappears with its index entries and speculative capacity. Earlier checked nodes remain intact, while rollback changes the cache namespace generation and permanently spends discarded logical identities under (`rule:cas:constant-cache-key`). A saturated generation permits independent checking but no retained hit. Spent Work stays on the monotone caller ledger, following (`rule:cas:constant-cache-lifecycle`) and (`rule:cas:pi-bound-cache-accounting`).

**Rule (One retained judgment payload account)** · `rule:cas:anonymous-judgment-accounting`

Every registered graph-owned judgment contributes its conservative checked payload, complete key and kind-specific metadata allowance once to `State.judgment_bytes` and one node to `retained_judgment_count`; that payload is also part of the graph’s `PayloadBytes` occupancy. Vertex and edge ceilings separately bound graph structure, and indexes reference the graph-owned result. Every exact judgment caller registers or refreshes the complete graph-judgment total plus unpublished receipt payload in `Budget.checked_records`, including an empty owner; subsequent ledger checks and `ResourcePolicy::from_budget` native preflights include that registration automatically. Native `ResourcePolicy::compatibility()` routes instead use default physical ceilings and have no caller staged ceiling. A strong owner identity selects and authenticates its entry in the receiving ledger’s own table with one logical Work visit. The 128-byte registration amount is a declared logical metadata allowance; configured registration count separately bounds fixed-size index backing and retained owner identities. Rollback restores the reservation for earlier surviving judgment payload and surviving unpublished payload, including an empty registration, while removing the speculative suffix and preserving spent Work. Graph namespace invalidation does not release storage still retained. Constant, enclosure, LC root and indexed source-substitution callers rely on that reservation beside scratch instead of adding the graph total again. Portable cache ownership remains separate under (`rule:cas:lemma-cache-accounting`). Each active reservation composes with unrelated caller payload exactly once; lookup policy follows its actual index or scan under (`rule:cas:anonymous-judgment-key`).

**Rule (Local evidence boundary)** · `rule:cas:anonymous-judgment-locality`

A fresh store reconstructs its own checked judgments independently. A retained node is neither a portable witness nor a new source hypothesis: witness export and replay continue to use their existing canonical statements and complete independent checks under (`rule:cas:lemma-cache-key`), (`rule:cas:lemma-cache-transaction`) and (`rule:cas:scalar-kernel-wire`). Store identity, rollback generation and runtime index state do not enter portable witness bytes. The immutable graph and its publication synchronization preserve `Cas` as `Send` and `Sync`, following (`rule:cas:anonymous-judgment-rollback`).

## Shared judgment ownership · `sec:cas:shared-judgment-ownership`

**Decision (Guard the existing store)** · `dec:cas:shared-judgment-owner`

Choose `Arc<Mutex<Cas>>` for the selected scalar and lattice graph owners. Their fallible `cas` accessors return one exclusive guard; live enclosure receivers accept the guard's `&mut Cas`. The guard protects the existing `State.graph`, whose borrowed records remain valid until that guard is released, under (`def:cas:anonymous-judgment-node`). An outer owner lock avoids a second graph and does not require interior mutability in graph records. Scalar inventories and Machin certificates now follow the same staged graph route under (`rule:cas:scalar-graph-publication`), (`rule:cas:pi-graph-publication`).

**Rule (One enclosing attempt)** · `rule:cas:shared-judgment-attempt`

One held guard and one staged attempt span independent checking, scalar judgment admission and the enclosing receiver's final receipt copy and containment checks. `Cas::with_enclosure_attempt` supplies a restricted `EnclosureAttempt` view for scalar and original-box checks; that view cannot mutate unrelated graph records. Nested checks use the same store and cumulative ledger without reacquiring the owner lock. The final successful operation publishes the entire checked suffix; any refusal discards that suffix and restores its reservation while preserving earlier evidence and spent Work under (`rule:cas:scalar-graph-publication`). Existing proof transactions include staged publication in their own graph journal under (`rule:cas:anonymous-judgment-rollback`), (`test:unit:scalar-graph-nested-refusal`).

**Rule (Generation and retained ownership)** · `rule:cas:shared-judgment-ledger`

An actual graph rollback preserves the logical-identity high-water marks and advances the memo generation, invalidating graph-owned judgment reuse in the previous generation. Discarding an unpublished staged suffix assigns no graph identifier; it restores the caller's reservation without refunding Work under (`rule:cas:scalar-graph-publication`). Saturation disables these graph-owned hits; sealed portable evidence has the separate retention lifetime of (`rule:cas:lemma-cache-lifetime`). Every kind in the graph's exhaustive judgment register contributes to its retained count and payload total, including enclosures; neither constant payload nor later registered kinds are omitted merely because callers have different admission routes.

Scalar and Machin admission/citation, constant and enclosure callers, and all other exact judgment scopes install or refresh the common ledger registration, including every committed graph judgment plus unpublished receipt payload under (`rule:cas:scalar-record-cache-accounting`) and (`rule:cas:pi-bound-cache-accounting`). Graph retention is counted once even for an initially empty owner. Staged publication transfers pending bytes into the graph account before computing the prospective reservation; it does not add the moved payload again. Speculative growth rolls back with its attempt, while graph rollback invalidates earlier reuse generations and restores this owner’s surviving ledger reservation without refunding Work. Other owners’ reservations remain intact.

Every participating scope registers its owner on first use and retains that reservation while its payload lives; rollback restores surviving earlier payload and forget releases it at the end of its lifetime. Its 128-byte logical metadata allowance and complete judgment bytes compose with other owners and caller reservations; the constant-only boundary is recorded by (`test:integration:constant-cache-storage-boundaries`).

**Rule (Scoped complete graph reservation)** · `rule:cas:retained-graph-scope`

`Cas::with_retained_graph` computes its complete graph inventory and owns a callback’s reservation through `Budget::with_retained_payload`. It registers or refreshes this graph’s judgment bytes through the ledger of (`rule:cas:shared-judgment-ledger`), including on a fresh ledger. Other owners and prior caller reservations remain additive. The operation accepts no byte count, exposes no raw registration helper, and restores the scoped allowance on success or error without refunding Work. Registration and refresh each cost one logical Work visit. The callback separately accounts for its authority copies, inputs, outputs and scratch. Exact and one-below controls cover fresh, registered, unrelated and caller-reserved ledgers with typed failures, callback lifetime and consumed Work (`test:unit:retained-graph-fresh`), (`test:unit:retained-graph-registered`), (`test:unit:retained-graph-unrelated`), (`test:unit:retained-graph-caller`).

**Example (Mixed retained payload and caller reservation)** · `ex:cas:mixed-judgment-accounting`

One original scope retains a constant, scalar inventory, Machin certificate and enclosure for 520, 904, 936 and 2,240 bytes: four graph judgments totaling exactly 4,600. Replaying its portable reflexivity proof adds 948 ordinary graph bytes and a separately owned 5,672-byte cache entry; those are not additional anonymous-judgment payload (`test:unit:retained-judgment-mixed-payload`). The shared registration is 4,728 bytes including its one 128-byte owner allowance. A constant admitted after a scalar inventory immediately refreshes the existing registration (`test:unit:retained-judgment-registration-growth`). A warm constant citation beside that registration, the portable cache and 31 caller bytes succeeds at 10,431 staged bytes and refuses at 10,430, with 10 Work total: seven prior, two shared owner visits and one selected citation (`test:unit:retained-judgment-mixed-reservation`). An enclosure citation uses that same total, and repeated public callers retain no duplicate graph payload (`test:unit:retained-judgment-enclosure-reservation`), (`test:unit:retained-judgment-mixed-warm-callers`). Two owners retain 9,456 registered bytes and charge one and two registration visits respectively; late enclosing refusal removes its new judgment, preserves the earlier graph payload and never refunds Work (`test:unit:retained-judgment-multiple-owners`), (`test:unit:retained-judgment-late-refusal`).

**Rule (Synchronization and cost boundary)** · `rule:cas:shared-judgment-cost`

`Cas` remains `Send` and `Sync`: the graph continues to use its existing thread-safe fields, and `Mutex<Cas>` permits only one borrower for inspection or admission. A poisoned owner refuses access. Guard acquisition performs no graph copy, key encoding, registration or mathematical check; its fixed runtime synchronization and owner allocation must be measured separately from the caller's logical Work before accepting this route. Existing fixed owner metadata allowances must cover the wrapper, and no Work, storage limit or default may rise under (`dec:cas:shared-judgment-owner`), (`rule:cas:anonymous-judgment-accounting`). The measured comparison in (`ex:cas:shared-judgment-owner-cost`) covers cold and warm receipt Work, retained bytes and wrapper size; existing literal boundaries check the complete routed receivers.

**Example (Measured shared owner cost)** · `ex:cas:shared-judgment-owner-cost`

Before owner registration, deliberately failing host probes measured identical scalar receipt costs through `Mutex` and `RwLock`: 22,560 cold Work, 22,047 warm Work, 1,424 retained bytes and 1,488 ledger bytes. On the measured target the mutex wrapper adds 8 bytes and the reader/writer wrapper 16; both shared pointers have the same width as the replaced `Rc`. The existing 256-byte selected-owner metadata envelope covers the mutex wrapper without raising its bound. The selected owners already share through single-threaded physical snapshots, and every potentially admitting check would require an initial write guard; choose the smaller mutex under (`dec:cas:shared-judgment-owner`). Synchronization itself spends no logical Work and performs no graph traversal; this is an explicit fixed runtime cost, not a key, registration or transaction charge. The ownership change introduces none of those three operations under (`rule:cas:shared-judgment-cost`).

**Theorem (Closed constant preparation)** · `thm:cas:constant-closed-preparation`

Formal schema `constant.closed-preparation`, version 1. The complete original closed expression is finite real and has the independently checked normalized value and sign. Required premises: Original `DomainGuard` and normalized `Equality` evidence in the identical declaration, context and stratum, checked under (`def:cas:constant-preparation`). Standing: Lemma; instances are CAS-checked.

**Theorem (Checked scalar record inventory)** · `thm:cas:scalar-checked-record-inventory`

Formal schema `scalar.checked-record-inventory`, version 1. Every ordered record in the complete scoped scalar certificate has the independently reconstructed exact meaning retained at its position. Required premises: Complete canonical original scope and ordered record laws, exact closed native meanings, backwards record dependencies and original-target equality checked under (`rule:cas:scalar-kernel-certificate`). Standing: Lemma; instances are CAS-checked.

**Rule (Staged scalar graph publication)** · `rule:cas:scalar-graph-publication`

A checked scalar inventory is an `AnonymousLemma` vertex reached through an authenticated `CheckedEvidence` edge from its original expression, with separate original-expression, context and input-family dependencies under (`thm:cas:scalar-checked-record-inventory`), (`rule:cas:anonymous-judgment-evidence`). The kind-specific ordered index shares canonical key bytes with the node and contains only keys and node identifiers. Cold validation stages the complete checked payload until the enclosing receipt and consumer's final copy or containment succeeds; publication preflights the entire staged suffix before any graph edit. Warm validation borrows the authenticated graph payload and creates no staged inventory under (`rule:cas:shared-judgment-attempt`), (`rule:cas:scalar-record-cache-accounting`). Literal 22,600/22,599 cold receipt boundaries preserve every graph byte on refusal, and a later consumer refusal discards the completed inner receipt's staged suffix while retaining spent Work (`test:unit:scalar-graph-cold-receipt-boundary`), (`test:unit:scalar-graph-enclosing-receipt-refusal`). A wrong-node index or missing checked-evidence edge refuses at `checked scalar records` before reuse (`test:unit:scalar-graph-evidence-authentication`).

**Rule (Frozen environment admission)** · `rule:cas:frozen-environment-admission`

A sealed `FrozenEnvironment` owns one independently validated, canonically sorted declaration table and its exact encoded signature. Field, branch and all declaration meanings are immutable; the name-comparison policy is authenticated on each use, while active vertex, payload and staged-payload ceilings still contain the shared data. Work allowance is not semantic identity. Headers retain the same checked allocation instead of copying its table or repeating validation and sorting. Fresh graphs retain their own header identities, scalar-space dependencies, Free symbols and relation edges, and canonical export retains the ordinary record bytes under (`rule:cas:anonymous-judgment-accounting`), (`rule:cas:anonymous-judgment-locality`) and the root decision “Freeze environments before registration reuse”.

**Example (Frozen environment admission boundaries)** · `ex:cas:frozen-environment-work`

Freezing remains 3,046 Work for three declarations and 67,240 for 33. With a shared header signature and request-local Free-name lookup, fresh admission costs 5,686 and 7,936 Work. Complete cold totals are 8,732 and 75,176. The remaining 2,250 admission growth between these environments is complete canonical-key probing; a requested 23-byte Free name costs 24 Work in either declaration population. Current policy, reference checks, fresh identities and the ordinary retained/staged byte ceilings remain active. Literal success/one-below pairs pin freezing, fresh admission and complete cold totals, with exact canonical snapshot equality to ordinary admission, under (`rule:cas:frozen-environment-admission`), (`rule:cas:registration-key-segment-accounting`), (`test:unit:frozen-environment-work-boundaries`).

**Example (Measured structural registration work)** · `ex:cas:registration-key-segment-baseline`

Before signature sharing, the three-declaration frozen fixture encoded 964 structural-key bytes and spent 977 on index probes. The header contributes 259/260: two tag bytes, 231 frozen signature bytes, two collection counts totaling eight bytes and two actual scalar-space identities totaling eighteen bytes. The two registered scalar-space keys contribute 43/45. Three 77-byte Free keys and two 50-byte relation keys are each encoded and probed twice, contributing 662/672; their names and sorts are schema-dependent, while their header and operand references must name the current graph. The header signature grows to 2,481 bytes for 33 declarations, yielding a 2,509-byte key and 2,510-unit probe; the other key families stay fixed. These failing measurements identify the invariant signature copy separately from full-byte lookup and fresh references under (`ex:cas:frozen-environment-work`), (`rule:cas:frozen-environment-admission`), (`rule:cas:registration-template-authority`).

**Decision (Retain canonical environment bytes in header keys)** · `dec:cas:registration-key-segment`

Frozen core-header admission retains the existing `FrozenEnvironment` signature as one segment of its structural key. The other segments encode the ordinary header tag, absent-parent marker, actual ordered scalar-space identities and empty declaration-space inventory. Ordinary contiguous keys and segmented keys compare by their complete concatenated bytes, preserving equality, total order and the existing comparator diagnostics. Only frozen core headers select this representation; ordinary and extended headers keep their admission route. Canonical export continues to reconstruct the same ordinary record under (`rule:cas:frozen-environment-admission`), (`rule:cas:anonymous-judgment-accounting`) and the root decision “Retain the invariant header-key segment”.

**Rule (Shared header-key accounting and publication)** · `rule:cas:registration-key-segment-accounting`

A segmented key charges one shared-reference acquisition plus construction of its fresh fields and the existing full-length index probe. Current caller and store ceilings still contain the complete logical key, retained payload and staged transaction; signature reuse never refunds spent Work or charges skipped byte copies. The immutable environment owns its sole signature, and the graph index and rollback journal retain references to that owner rather than a second checked-result cache. A refusal rolls back keys and graph records together; no reusable mutable state is installed by a failed attempt. Exact-byte comparison prevents a replaced environment from selecting the old header, while fresh declaration and endpoint validation still determine admission under (`dec:cas:registration-key-segment`), (`rule:cas:frozen-environment-admission`), (`rule:cas:scalar-graph-publication`), (`rule:cas:registration-template-publication`), (`test:unit:frozen-header-keys-preserve-mixed-interning`), (`test:unit:frozen-header-replaced-environment-refuses-stale-drafts`).

**Example (Shared header-key Work and independent records)** · `ex:cas:shared-header-key-work`

Header-key construction now costs 29 Work for either measured environment: 28 fresh framing bytes and one shared-reference acquisition. Full logical lengths remain 259 and 2,509, so probes still cost 260 and 2,510 and storage accounting still includes every canonical byte. The other key families retain their 705 construction and 717 probing Work. Ordinary and shared keys select identical records in either insertion order, including a graph that allocated Complex before Real; this checks the actual scalar-space suffix rather than assuming empty-store identifiers. Replacing all three declaration sorts refuses stale Free drafts on both paths and rolls back the new header key; matching replacement drafts then produce identical complete canonical records under (`ex:cas:registration-key-segment-baseline`), (`rule:cas:registration-key-segment-accounting`), (`test:unit:frozen-header-keys-preserve-mixed-interning`), (`test:unit:frozen-header-replaced-environment-refuses-stale-drafts`), (`test:unit:frozen-environment-work-boundaries`).

**Rule (Structural probes belong to each graph)** · `rule:cas:registration-key-probes`

In the measured closed schema, each 77-byte Free key contains nine bytes of current header reference and 68 bytes of fixed operator/sort/framing data; each 50-byte relation key contains 27 bytes of current header/operand references and 23 fixed bytes. Across both expression-key passes, that is 162 reference bytes and 500 schema-dependent bytes. The 43 scalar-space key bytes describe fixed registered specifications. Reusing any of those encodings would still require authenticating their actual current references, and an index hit or miss belongs to the receiving graph even when independently constructed keys have equal bytes. The segment increment therefore retains all complete probes and all expression checks under (`ex:cas:registration-key-segment-baseline`), (`ex:cas:shared-header-key-work`), (`rule:cas:registration-template-authority`).

**Example (Declaration-name lookup allowance)** · `ex:cas:registration-name-lookup-allowance`

`declaration_index` now charges the requested UTF-8 name length plus one probe before the existing sorted-table binary search, including an empty table. For the three used 23-byte Free names, each lookup costs 24 Work at both three and 33 declarations, totaling 72. The previous schedule prepaid 768 and 1,792 per name from the 256-byte policy ceiling and declaration count. Membership still depends on the frozen table and requested names, while current-header authentication and requested-sort checks remain required under (`ex:cas:frozen-environment-work`), (`rule:cas:frozen-environment-admission`), (`rule:cas:registration-template-authority`).

**Example (Unshipped byte-metered lookup experiment)** · `ex:cas:registration-byte-lookup-experiment`

Replacing the prepaid lookup allowance with a comparator that charges each inspected UTF-8 byte pair before comparing it, stops at the first difference and preserves ordinary length ordering measures 46, 23 and 46 Work for the three used names at three declarations, and 72, 49 and 26 at 33; an empty-key comparison has a one-unit minimum. The lookup totals are 115 and 147, and complete fresh registration measures 5,681 and 7,963 Work, compared with the requested-key tariffs of 5,683 and 7,933 at the time of that experiment. The experiment retains the same binary search and adds no cached verdict or resolved-slot authority. Its comparator and failing probe remain outside the implementation; the current requested-key tariff and pins are stated in (`ex:cas:frozen-environment-work`) and (`ex:cas:registration-name-lookup-allowance`). This remains a separate finer-counting experiment under (`cav:cas:registration-byte-lookup-scope`).

**Caveat (Lookup accounting affects bounded outcomes across crates)** · `cav:cas:registration-byte-lookup-scope`

The earlier experiment reported 110 affected tests: 40 CAS, 31 bindings and 39 matrix. A complete rerun on the current baseline instead identifies 128 existing tests: 55 CAS, 31 bindings and 42 matrix, classified individually in (`ex:cas:declaration-lookup-failure-census`). There are 105 falling Work assertions, 22 bounded-outcome changes and one same-phase refusal-diagnostic change. The shared lookup serves declared function signatures, symbolic extent parameters, conservative header extensions and named declaration spaces as well as Free symbols. Incremental consumption is selected by (`dec:cas:declaration-lookup-consumption`), but the category (c) finding in (`cav:cas:lookup-refusal-diagnostic`) keeps implementation deferred. The requested-key lookup schedule retains the verified header-key segment; incremental byte-comparison remains deferred under (`ex:cas:registration-byte-lookup-experiment`), (`rule:cas:anonymous-judgment-accounting`), (`rule:cas:registration-template-publication`), (`dec:cas:registration-key-segment`).

**Example (Complete lookup failure census)** · `ex:cas:declaration-lookup-failure-census`

The byte-metered experiment on commit `c43e30c01ed975f55b33cd10e05611fbac8fc0a3` produces 128 affected existing tests: 55 in CAS, 31 in bindings and 42 in matrix, replacing the earlier count of 110 in (`cav:cas:registration-byte-lookup-scope`). There are 105 first failures on falling Work assertions, 22 changed bounded outcomes and one changed exhaustion diagnostic with the same refusal type and phase. The workspace run has 2,595 passing tests and 129 failures including one deliberately failing measurement, which is excluded from those counts. The root table “Declaration lookup experiment failure inventory” in `docs/design/units-design.md`, identified by ``tab:nrz:declaration-lookup-failure-inventory``, records every test, old and new observation, classification and bounded-outcome merits review; assertions behind the first failure remain unverified. The experiment is removed and implementation remains deferred under (`crit:cas:declaration-lookup-adoption`), (`cav:cas:lookup-refusal-diagnostic`).

**Example (Short and long lookup measurements)** · `ex:cas:declaration-lookup-byte-boundaries`

For one-byte names at three and thirty-three declarations, the experimental lookup costs 2 and 6 Work and fresh Free admission costs 897 and 901; for 256-byte names the corresponding costs are 512 and 771, and 3,447 and 3,706. Equal-length absent names refuse with `Invalid(Sort)` after 705, 709, 2,235 and 2,494 Work respectively and preserve graph counts. The former lookup charges are 768 for either name length at three declarations and 1,792 at thirty-three. These are measurements, not shipped `N`/`N−1` tests: literal success, one-below and old/new-boundary refusal twins and an independent name-ceiling test remain required by (`crit:cas:declaration-lookup-adoption`), using the consumption rule in (`dec:cas:declaration-lookup-consumption`).

**Caveat (Same-phase exhaustion diagnostic changes)** · `cav:cas:lookup-refusal-diagnostic`

The following diagnostic describes the earlier byte-metered lookup experiment, not the current selected-preflight implementation. In that experiment, the matrix test `integration::acceptance::symbolic_budget::integrated_full_ladder_succeeds_at_default` was category (c): it returned `Outcome::Exhausted` for `ReplayWork` at limit 2,000,000 and location `typed witness DAG`, while `needed` changed from 2,000,017 to 2,000,080. The refused run records 1,880,233 generation Work and 1,999,024 replay Work, so the next unperformed replay charge is 1,056 and exceeds the remaining 976 units. The location assertion passes before the differing assertion; neither a new typed outcome nor a different phase is established. `needed` describes the attempted next charge, not consumed Work, so its 63-unit rise is neither a falling Work pin nor a proof of increased total effort. The existing assertion compares formatted fault text. That byte-metered lookup adoption remains deferred until its diagnostic change is reviewed without raising a limit or accepting a larger pin. The current bounded outcome admits the complete ladder at the unchanged default `Work` and `ReplayWork` allowances of 2,000,000 and retains a checked numerical result and provenance. The explicit caller Work boundary is 1,930,137, with an adjacent one-below refusal at `request execution`; the explicit maximum replay boundary remains 679,647, with an adjacent one-below refusal at `proof admission` after 679,646 consumed replay Work. The measurement and proposed consumption policy alone are retained under (`crit:cas:declaration-lookup-adoption`), (`rule:cas:declaration-lookup-refusal-reporting`), (`ex:cas:declaration-lookup-failure-census`).

**Decision (Proposed consumption for declaration lookup)** · `dec:cas:declaration-lookup-consumption`

The proposed lookup meter consumes Work immediately before each compared UTF-8 byte pair, without a worst-case reservation or a refund. Adoption of that consumption rule remains open while (`cav:cas:lookup-refusal-diagnostic`) requires review. Binary search retains its existing midpoint and branch decisions; a completed comparison has ordinary string ordering. No table copy, resolved slot, cached verdict or reusable authority is introduced. The consumed unit pays the byte comparison and its fixed loop bookkeeping; final length ordering belongs to the last compared pair, and a comparison with an empty key consumes one unit. An empty declaration table performs no comparison and costs zero. This replaces only the lookup allowance described by (`ex:cas:registration-name-lookup-allowance`), leaving sorting and signature checks under (`rule:cas:frozen-environment-admission`) unchanged.

**Rule (Lookup exhaustion uses the active cumulative allowance)** · `rule:cas:declaration-lookup-allowance`

Before each unit, let `U` be the caller ledger's already consumed Work and `L` its currently effective Work ceiling, including the store intersection and any enclosing checking reservation. The next comparison is permitted exactly when `U + 1 <= L`; success records `U + 1`, while refusal reports Work exhaustion with limit `L` and needed `U + 1` and leaves the counter at `U`. The failed unit is not performed, previous units are never refunded, and restoring an enclosing allowance never restores spent Work. Lookup itself makes no additional reservation. A literal cumulative success boundary `N` and refusal at `N−1` therefore differ by exactly one compared unit, under (`dec:cas:declaration-lookup-consumption`), (`rule:cas:anonymous-judgment-accounting`).

**Rule (Lookup refusal reports the attempted charge)** · `rule:cas:declaration-lookup-refusal-reporting`

A Work refusal is judged against the effective allowance of (`rule:cas:declaration-lookup-allowance`), not the former worst-case prepayment or an estimate of whole-operation completion. For an attempted charge `c`, `needed` means the already consumed `U` plus that unperformed charge, `U + c`; the ledger remains `U`. Lookup has `c = 1`, while existing downstream operations retain their multiunit charges. An independent service checker may report its own Work exhaustion as `ReplayWork` without changing the numbers. When replay instead shares a cumulative ledger beginning at `I`, its effective ceiling is the lesser of the outer ceiling and `I + R`, where `R` is the replay allowance; if the replay ceiling is the tighter one, the existing wrapper reports limit `R` and needed `U + c − I`, both relative to that same replay origin, otherwise it reports the outer Work figures. This preserves one attempted-charge meaning in each reported ledger under (`rule:cas:declaration-lookup-allowance`), (`rule:cas:anonymous-judgment-accounting`).

**Example (Cheaper lookup can increase an exhaustion diagnostic)** · `ex:cas:declaration-lookup-exhaustion-prefix`

Reducing early lookup charges lets a fixed allowance contain a longer prefix of subsequent charged operations. The first refused multiunit charge can therefore change, so its attempted cumulative value `U + c` can be larger even though complete execution costs less; the attempted value is not a monotone measure of total cost. The `typed witness DAG` location covers several charges, including encoded bytes and record-footprint work, so the unchanged location alone identifies neither a particular charge nor its size. The explicit full-ladder replay measurement falls from 2,116,155 to 2,096,548 Work while the default-limit refusal's `needed` rises from 2,000,017 to 2,000,080. This explains why those measurements are compatible without attributing the refusal to an unmeasured individual DAG operation or treating it as a larger declaration lookup. Exact final refusal charge attribution remains open in (`cav:cas:lookup-refusal-diagnostic`), with `needed` interpreted only by (`rule:cas:declaration-lookup-refusal-reporting`); the falling complete-cost assertion is recorded in the root table “Declaration lookup experiment failure inventory”, summarized by (`ex:cas:declaration-lookup-failure-census`).

**Rule (Lookup results retain their original authority)** · `rule:cas:declaration-lookup-authority`

Conservative header extensions and declaration-space binding in `header.rs`, and symbolic extent validation and selected-sort lookup in `validation.rs`, all use the same `declaration_index` meter. The selected-sort helper retains its Free-symbol, declared-function, algebraic-root, derivative, generalized-derivative and named-case coordinate consumers and its existing signature charges. Membership remains only an index into the exact sorted declaration table: current environment policy, requested sort, spaces and endpoint identities still authenticate independently. A missing name still returns absence; a resource refusal returns no partial result and the existing enclosing graph transaction rolls back its suffix while retaining spent Work. Completed verdicts and canonical evidence bytes must remain identical under (`rule:cas:declaration-lookup-allowance`), (`rule:cas:frozen-environment-admission`), (`rule:cas:registration-template-publication`).

**Criterion (Declaration lookup adoption evidence)** · `crit:cas:declaration-lookup-adoption`

Adoption requires a complete inventory of falling Work pins and individually justified bounded-outcome changes, with every other difference investigated before implementation. Short and long successful lookups at three and thirty-three declarations need literal `N`/`N−1` pairs and atomic refusal twins at their former and proposed boundaries; compared-byte charges must be independent of the admitted name-byte ceiling. Every changed test expectation and quoted figure belongs with the accounting implementation, and canonical bytes, limits, defaults and `Cas` thread safety must be preserved under (`rule:cas:declaration-lookup-authority`), (`cav:cas:registration-byte-lookup-scope`).

**Rule (Registration template authority)** · `rule:cas:registration-template-authority`

A retained homogeneous declaration recipe must reference the actual admitted header, free-symbol nodes and ordered association edges in the authenticated graph owner and generation. Those checked records supply schema authority, not arithmetic proof or a portable witness; shared scalar-space nodes remain graph dependencies rather than copied checked-result lists. Instantiation changes only explicitly fresh declaration identities and their dependent references, preserves the admitted sorts and closed relation schema, and authenticates complete policy compatibility before reuse. Ordinary independent admission of the same requested fresh declaration must yield identical canonical evidence under (`rule:cas:anonymous-judgment-key`), (`rule:cas:anonymous-judgment-locality`); the root decision “Retained quantity registration authority” assigns physical descriptor and snapshot checks to bindings.

**Rule (Registration template publication and accounting)** · `rule:cas:registration-template-publication`

The planned declaration instantiation must share the existing staged journal with its enclosing consumer, preflight complete new identities and edges, and publish only after the last fallible result preparation. A refusal removes the suffix and any newly retained recipe while preserving earlier checked graph payload and consumed Work; rollback invalidates prior-generation recipes and never reuses their discarded identifiers. A warm request pays actual authentication, containment, fresh construction, canonical encoding and publication costs instead of skipped schema checks. Owner destruction or generation saturation prevents hits, and synchronization must preserve `Cas` as `Send` and `Sync`, under (`rule:cas:registration-template-authority`), (`rule:cas:scalar-graph-publication`), (`rule:cas:anonymous-judgment-accounting`), (`rule:cas:anonymous-judgment-rollback`).

**Example (Full journal checkpoint comparison)** · `ex:cas:scalar-graph-checkpoint-cost`

Before owner registration, a deliberately failing probe measured 22,816 cold Work and 22,272 warm Work when each scalar receipt took a full graph journal checkpoint, exceeding the earlier 22,560 cold and 22,047 warm figures by 256 and 225 Work, respectively. Staging under (`rule:cas:scalar-graph-publication`) keeps new payload unpublished through the final fallible operation and uses the existing bounded record-copy allowance for the move into graph storage. An enclosing proof already owns its metered graph journal and retains the new scalar node in that journal; a standalone receipt needs no additional counter checkpoint under (`rule:cas:anonymous-judgment-rollback`).

**Definition (Retained checked constants)** · `def:cas:constant-cache`

`Cas::prepare_constant(context, original, budget)` retains one anonymous graph judgment for the original closed expression and its complete context under (`thm:cas:constant-closed-preparation`). Its `PreparedConstant` is borrowed through the original expression’s checked-evidence edge, with formal `DomainGuard` and `Equality` premise kinds under (`rule:cas:anonymous-judgment-evidence`). The first request runs the ordinary checks of (`def:cas:constant-preparation`); later requests share the graph-owned result (`test:integration:constant-cache-reuses-checked-preparation`). Ordinary `ExactConstant::from_expression` remains independent of this opt-in service.

**Rule (Closed constant graph publication)** · `rule:cas:constant-graph-publication`

The first migration stores each preparation as an `AnonymousLemma` vertex in the authoritative source graph, with original-expression and context dependencies and an incoming checked-evidence edge under (`def:cas:anonymous-judgment-node`). Successful preparation adds one vertex and three edges; a warm citation preserves the complete graph snapshot (`test:unit:constant-graph-checked-evidence`). The existing graph journal removes a refused enclosing operation’s new lemma and restores the retained count and payload without refunding Work (`test:unit:constant-graph-enclosing-refusal`). A copied store reconstructs independently, and a missing checked-evidence edge refuses at the citation boundary (`test:unit:constant-graph-owner-separation`), (`test:unit:constant-graph-missing-evidence-refuses`). Witness bytes, export Work and independent replay remain unchanged (`test:integration:anonymous-constant-preserves-witness`), following (`rule:cas:anonymous-judgment-locality`).

**Rule (Complete local constant keys)** · `rule:cas:constant-cache-key`

The key combines the closed-constant judgment kind, `constant.closed-preparation@1`, canonical original expression and context references, authenticated store ownership and rollback generation under (`rule:cas:anonymous-judgment-key`). The graph’s canonical index owns only keys and node identifiers. Inside that immutable graph namespace, these references identify all ordered operand, declaration, assumption and family dependencies; normalized values and printed names never authorize reuse (`test:integration:constant-cache-original-identity`), (`test:integration:constant-cache-context-and-owner`), (`test:integration:constant-cache-declaration-identity`). A new store or rollback requires fresh checking, and a saturated generation disables hits (`test:unit:constant-cache-rollback-generation`), (`test:unit:constant-cache-saturated-generation`). This local content identity complements the portable complete-byte key of (`rule:cas:lemma-cache-key`).

**Rule (Retained finite-real identities)** · `rule:cas:constant-cache-identities`

For a checked finite real value x, `x*1 = x` and `x+0 = x`. `PreparedConstant::identity` returns a sealed `ConstantIdentity` borrowing that exact preparation as its sole nonliteral premise and exact result; `positive` exposes only its already checked strict sign (`def:cas:constant-preparation`), (`test:integration:constant-cache-closed-fixtures`). The retained preparation is a graph lemma under (`def:cas:anonymous-judgment-node`); an inline identity borrows its checked evidence and creates no portable witness or hypothesis discharge. It cannot be supplied as an independent `VerifiedWitness` under (`rule:cas:anonymous-judgment-locality`).

**Example (Checked constant lookup costs)** · `ex:cas:constant-cache-costs`

The first direct `2*Pi` preparation costs 28,004 Work, exactly the uncached admission; its second request costs two Work: one selected citation and one owner visit. Its complete canonical graph key uses 24 bytes: disjoint vertex and judgment-kind tags, the registered schema revision and both canonical original references (`test:unit:constant-graph-checked-evidence`), (`rule:cas:anonymous-judgment-key`). Each identity citation costs one Work, including both repetitions of `Pi*1` and `Pi+0`, and borrows the same retained evidence (`test:integration:constant-cache-reuses-checked-preparation`), (`test:integration:constant-cache-closed-fixtures`). Literal N/N−1 boundaries include zero available Work for a hit and prior cumulative caller Work (`test:integration:constant-cache-work-boundaries`); the uncached costs remain those of (`ex:cas:constant-two-pi-costs`), (`ex:cas:constant-pi-costs`).

**Example (Checked constant retained storage)** · `ex:cas:constant-cache-storage`

The direct `2*Pi` preparation retains 3,654 logical bytes, including its normalized graph, canonical value bytes, anonymous node, checked-evidence edges and canonical-index metadata under (`rule:cas:anonymous-judgment-accounting`). Literal output boundaries check hits at 3,654 and 3,653 bytes, while staged-payload hit boundaries are 3,782 and 3,781; output boundaries check miss publication at 3,654 and 3,653 (`test:integration:constant-cache-storage-boundaries`), (`test:integration:constant-cache-miss-storage`). One caller-retained input byte and a failed second insertion preserve prior evidence and restore temporary limits while keeping spent Work (`test:integration:constant-cache-retained-refusals`), (`rule:cas:constant-cache-key`).

**Rule (Checked constant cache lifecycle)** · `rule:cas:constant-cache-lifecycle`

Eligible hits charge one Work for the selected citation and authenticate the direct checked-evidence edge after canonical interning lookup under (`rule:cas:anonymous-judgment-evidence`). Misses reserve existing retained payload beside ordinary admission scratch, then publish the node and its edges only after storage checks succeed; the ordinary admission allowance covers this bounded publication. The graph’s transaction journal removes refused additions without refunding spent Work (`test:integration:constant-cache-work-boundaries`). Foreign handles refuse at handle authentication, and an original zero divisor refuses at the closed sign checker without changing earlier source nodes or retained judgments (`test:integration:constant-cache-context-and-owner`), (`test:integration:constant-cache-domain-refusal`).

**Definition (Positive exact square roots)** · `def:cas:constant-square-roots`

`ExactConstant::from_expression` admits strict-real square roots of rational expressions and positive Pi monomials after checking every original operand and its strict sign. `PositiveConstant::sqrt` constructs the same checked expression from an already admitted positive value; a radicand outside those fragments still refuses (`rule:cas:constant-square-root-boundary`). A non-square rational remains exact root syntax, never a floating value (`test:integration:constant-square-root-exact-rules`).

**Rule (Checked square-root normalization)** · `rule:cas:constant-square-root-normalization`

An exact rational root is published only when the proposed numerator and denominator square back to the original reduced components. Positive root atoms retain complete canonical rational components and an explicit Pi-factor tag; their even powers use the defining square, and products combine only already proved positive radicands, establishing `sqrt(a*b) = sqrt(a)*sqrt(b)` on that domain. Consequently `sqrt((3/7)^2) = 3/7`, `sqrt(2)*sqrt(3) = sqrt(6)` and `sqrt(2)*sqrt(8) = 4` reduce exactly (`test:integration:constant-square-root-exact-rules`). Ordinary polynomial callers retain their earlier fragment; only closed constant normalization and its independent equality check enable these rules (`test:unit:constant-preparation-costs`).

**Rule (Positive Pi monomial roots)** · `rule:cas:constant-square-root-pi`

A positive radicand `q*Pi^k`, with exactly rational `q > 0` and integral `k`, uses the strict positivity of Pi under (`def:cas:constant-preparation`). Euclidean division of `k` extracts whole Pi powers and leaves at most one Pi factor inside a root; products of already positive root atoms combine their rational components and Pi tags under (`rule:cas:constant-square-root-normalization`). Thus `sqrt((3*Pi/7)^2) = 3*Pi/7`, `sqrt(Pi)*sqrt(2*Pi) = Pi*sqrt(2)` and reciprocal Pi powers reduce exactly (`test:integration:constant-square-root-pi-rules`). The original quotient and square also retain their source-domain check, so a zero divisor still refuses before normalization (`test:integration:constant-square-root-pi-original-square`). Positive sums such as `Pi+1` still refuse, and a negative multiple of Pi refuses at the original sign checker (`test:integration:constant-square-root-pi-boundary`).

**Example (Certified Pi root boxes)** · `ex:cas:constant-square-root-pi-enclosures`

The unchanged finite Machin certificate and independently squared rational endpoints certify `sqrt(Pi)` inside `[1,2]` and the original `sqrt(2*Pi)` inside `[2,3]`; inward requests refuse without changing the source graph (`test:integration:constant-square-root-pi-enclosures`), (`rule:cas:constant-square-root-enclosures`). A forged Machin partial sum refuses at the finite certificate checker (`test:integration:constant-square-root-pi-certificate-refusal`). These values retain exact strict-real root syntax, and ordinary polynomial callers retain their earlier fragment (`rule:cas:constant-square-root-normalization`).

**Example (Pi square-root replay costs)** · `ex:cas:constant-square-root-pi-costs`

Direct `sqrt(Pi)` costs 59,638 Work to admit and 89,852 for its first enclosure through `PiBound`; the original `sqrt(2*Pi)` costs 81,516 Work to admit and 119,336 for its first enclosure. Later same-store enclosures cost 72,348 and 101,832 Work respectively (`test:integration:constant-square-root-pi-warm-costs`), (`def:cas:pi-bound-cache`). Literal N/N−1, prior-Work and spent-ledger checks preserve the original source graph on refusal (`test:integration:constant-square-root-pi-costs`). These are newly supported paths under (`rule:cas:constant-square-root-pi`); rational-root costs remain as pinned in (`ex:cas:constant-square-root-costs`).

**Rule (Certified square-root intervals)** · `rule:cas:constant-square-root-enclosures`

A rational result uses the existing `ExactRational` origin, preserving the complete original target (`test:integration:constant-square-root-lc-enclosure`), (`rule:cas:decision-enclosure-replay`). The existing `PiBound` interval route also propagates square roots: for nonnegative rational `n/d`, integer bit trials propose `k = floor(sqrt(n*d))`, and exact squaring independently checks the endpoints `k/d` and `(k+1)/d`, using a singleton when exact. Endpoint monotonicity then gives an outward interval, including `[1,2]` for `sqrt(2)`; inward requested boxes refuse at containment (`test:integration:constant-square-root-enclosures`). This route still checks and retains its supplied Machin certificate under (`rule:cas:pi-machin-certificates`); no floating estimate or unverified endpoint enters the bound.

**Example (LC period from its original coefficients)** · `ex:cas:constant-square-root-lc`

The original product with `L = 1/40` and `C = 1/100000` derives `tau = sqrt(L*C) = 1/2000`, and its exact-rational enclosure is the singleton `[1/2000,1/2000]`. At duration `1/100`, the canonical radian magnitude one gives `radian*(duration/tau) = 20` exactly, and division by the exact turn `2*Pi` gives `10/Pi` (`test:integration:constant-square-root-lc-phase`), (`test:integration:constant-square-root-lc-enclosure`). A substituted rational period refuses against the unchanged original root (`test:integration:constant-square-root-lc-enclosure`).

**Example (Direct rational square-root admission)** · `ex:cas:constant-square-root-direct-cost`

Admitting the direct `sqrt(1/4000000)` now costs 20,524 Work, with literal N/N−1 boundaries and the exact result `1/2000` (`test:unit:constant-square-root-admission-costs`). The earlier 1,047-Work grammar refusal is replaced by successful finite-real checking and independently checked normalization, rather than by a larger budget (`rule:cas:constant-square-root-normalization`).

**Example (Original square-root replay costs)** · `ex:cas:constant-square-root-costs`

The original `sqrt(2)` costs 57,717 Work to admit, 83,091 for its first enclosure through `PiBound`, and 65,587 for a later same-store enclosure (`test:integration:constant-square-root-warm-cost`), (`def:cas:pi-bound-cache`). The original LC product root costs 31,366 Work to admit and 33,710 to enclose through `ExactRational`; preserving the original product adds 10,834 Work over the direct rational radicand (`ex:cas:constant-square-root-direct-cost`). Literal N/N−1, prior-Work and spent-ledger checks leave source graph bytes unchanged on refusal (`test:integration:constant-square-root-costs`).

**Rule (Square-root enclosure validation cost)** · `rule:cas:constant-square-root-validation-cost`

The complete Machin certificate check costs 18,179 Work, including 680 retained bytes and 17,499 validation Work. The `sqrt(2)` enclosure ledger comprises 57,717 admission Work, that 17,499 validation Work and 7,875 for the cold lookup, retention and root bounds, so enclosure after admission adds 25,374 (`test:integration:constant-square-root-breakdown`), (`ex:cas:constant-square-root-costs`). The same store now retains the checked complete certificate under (`def:cas:pi-bound-cache`); a later citation costs 72 Work while preserving original admission and root-bound arithmetic (`test:unit:machin-cache-reuses-certificate`).

**Rule (Logical identities survive rollback)** · `rule:cas:logical-identity-lifetime`

Once a store token, vertex kind and serial designate an object, no later object under that token receives that identity. Per-kind allocation high-water marks survive admission and general transaction rollback, including inner success undone by outer refusal. A retained handle, cloned proof root or typed witness getter for a discarded object therefore continues to refuse with `InvalidCode::Reference` after replacement admission. Earlier handles keep their identities and remain valid (`test:unit:constant-cache-rollback-generation`), (`test:unit:lemma-cache-recycled-proof-refusal`), (`test:unit:logical-identity-nested-lifetimes`).

Retained counts and payload restore with the graph; allocation history never counts as retained storage or as a dense graph index. An intern hit preserves the existing identity, while identical content admitted after removal receives a fresh serial. Anonymous publication reserves its entire serial suffix before any graph edit or cache refresh. Overflow refuses with the existing typed vertex-capacity fault and leaves the requested suffix unallocated. Every namespace shares this policy, and test copies sharing one token also share its allocator (`test:unit:logical-identity-every-namespace`), (`test:unit:logical-identity-counter-boundary`), (`test:unit:logical-identity-exhausted-admission`), (`test:unit:logical-identity-divergent-test-copies`). Real constant, scalar, Machin, enclosure, prepared exponential and series publication controls preserve retained limits, journal removal and spent Work despite gaps (`test:unit:logical-identity-direct-judgments`), (`test:unit:logical-identity-staged-boundary`), (`test:unit:prepared-expm1-production-key`), (`test:crate:logical-identity-series-publication`).

Local structural references encode the kind and all 64 serial bits in nine bytes regardless of gaps; constant keys retain their 24-byte framing. Their encoding and Work accounting do not grow with the serial value. Runtime high-water state is absent from portable syntax, theorem and reuse records, whose bytes and fresh-store replay remain independent of failed and unrelated allocations. A local construction snapshot includes retained runtime identifiers, so successful retry snapshots can differ from clean-store snapshots even though immediate rollback restores the retained snapshot (`test:unit:logical-identity-fixed-width-keys`), (`test:unit:logical-identity-constant-keys`), (`test:unit:logical-identity-portable-histories`).

## Main concepts and types · `sec:cas:concepts`

`Cas` is an owned exact graph; its `Handle` and `Reference` values retain store identity. `Rational` and `ExactConstant` support bounded exact arithmetic, with `PositiveConstant` witnessing admitted strict positivity. For example, the LC coefficient product remains an exact rational before any numerical import:

```rust
use nrz_cas::{Rational, limits::{Budget, Limits}};

let mut budget = Budget::new(Limits::default())?;
let l = Rational::parse("1/40", &mut budget)?;
let c = Rational::parse("1/100000", &mut budget)?;
let expected = Rational::parse("1/4000000", &mut budget)?;
assert_eq!(l.mul(&c, &mut budget)?, expected);
# Ok::<(), nrz_cas::Fault>(())
```

The public modules organize the graph-to-proof flow:

- `syntax` supplies child-before-parent drafts, operators, sorts and scopes; `Cas::admit` validates them atomically.
- `domain` supplies declaration headers, contexts, exact regions and spaces. Declarations and assumptions remain distinct.
- `source` preserves each original operand occurrence, including inactive or cancellable operands. A complete walk yields a sealed `TraversalReceipt`; the client still checks physical validity.
- `request` pairs originals and their receipts in `CoveredInput`, then names a `Task`, limits and explicit premises. Outcomes distinguish proved, conditional, partial, refused, unsupported and exhausted work.
- `proof` exposes typed judgments, certificates and sealed `VerifiedWitness` values. `check_proof` reconstructs every rule application; `replay` checks portable bytes against an independently supplied expected judgment.
- `solving` supplies exact problems, coefficient domains, root selections, solution sets and checked coverage/presentation. Its capability registry separates represented syntax from executable checkers and producers.
- `limits` supplies finite ceilings and monotone `Budget` ledgers. Store ceilings cap request allowances.

Detailed source grammar and coverage contracts are in `src/source.rs`; proof/domain/replay contracts are in `src/proof.rs`, `src/domain.rs` and `src/wire_answer.rs`. Solving contracts live with the corresponding coefficient, family, tower, elementary and Real modules under `src/solving/`. `src/request.rs` describes search and calculus outcomes; the design arguments are in `docs/design/cas-design.md`, `docs/design/cas-piecewise-design.md` and `docs/design/cas-solving-design.md`.

**Requirement (Solve problem root)** · `req:cas:solve-problem-root`

`SolveProblemData::predicate` must reference a `Condition`, constructed with `Draft::Condition`; even a Boolean `Expression` is not a valid problem root. During `Cas::admit` of `Draft::Solve(SolveDraft::SolveProblem(...))`, the predicate-kind check refuses a non-Condition root with `FaultKind::Invalid(InvalidCode::Sort)` at `solving object admission`. This is the typed graph construction boundary (`sec:cas:concepts`), before certificate checking. Together with (`req:cas:conjunction-children`), it gives a solving problem a Condition root over Boolean structure while preserving the sorts of the original scalar operands (`sec:cas:guarantees`).

**Requirement (Conjunction children)** · `req:cas:conjunction-children`

Every child of `PredicateKind::And` must be an `Expression` with `Sort::Value(AtomicSort::Boolean)`. To construct an exact-linear residual system, admit each equality as an expression with `Operator::Predicate(PredicateKind::Equal)` and Boolean result sort, then use those expression references as the arguments of a `Draft::Condition` with `kind: PredicateKind::And` for the problem root (`req:cas:solve-problem-root`). A nested conjunction uses `Operator::Predicate(PredicateKind::And)` with the same Boolean child and result sorts. During `Cas::admit`, condition and expression validation first look up each child as an expression: a Condition child refuses with `FaultKind::Invalid(InvalidCode::Reference)` at `expression lookup`; an expression child with a non-Boolean sort refuses with `FaultKind::Invalid(InvalidCode::Sort)` at `draft validation`. These are syntax and sort refusals under (`sec:cas:guarantees`), not certificate refusals or judgments about whether the residual system has a solution.

## Checked selections and reading maps · `sec:cas:readings`

`readings::EntrySelection` checks a finite literal matrix selection against its source rectangle. Entry, ordered list, row, column and block requests retain their exact index sequence; lists may explicitly require column or row order. Bounds, duplicate entries, malformed shapes and violated order contracts have distinct named refusals. Logical shaped coordinates use column order, independently of the row-major storage of an explicit `Operator::Matrix` constructor.

`Cas::entry_set_relation` compares two admitted selection handles over one exact base. Its intersection follows the left selection's order and reports each shared base entry with both original positions. Both containments, set equality and disjointness are separate from `same_order`; equal sets in different orders remain distinct readings. `Cas::entry_coverage(base,selections,budget)` reports uncovered entries and multiply covered entries with their multiplicities in logical column order. Repeated list members count repeatedly; an empty base is covered exactly once by an empty list.

The entry judgments refuse nonselection operands as `SelectionExpected`, different symbols as `SelectionBase`, a reused symbol under a changed declaration snapshot as `SelectionDeclaration`, and different retained definitions of one declaration as `SelectionDefinition`. Foreign handles retain `ForeignHandle`. Neither equal extents nor matching display names authorize comparison, and no numerical value enters these judgments.

Entry judgments publish no graph records. For operand lengths `n,m` and maximum base-key byte length `k`, relation Work is `4+k+n*(n+1)+m*(m+1)+n*m+max(n,m)+min(n,m)`: selection validation, base checks, entry comparisons, order comparison and result reservation. Its staged and output capacity is `16*min(n,m)` bytes. For base size `b` and selection lengths `n_j`, coverage Work is `1+4*b+sum(4+k_j+n_j*(n_j+2))`; the simultaneous count and result arrays reserve `32*b` staged bytes and `24*b` output bytes. The caller's cumulative ledger and store ceilings both apply. Public boundary tests pin Work and both payload ceilings at `N` success and `N−1` refusal, without changing existing operations or their pins.

`readings::AffineMap` stores rational `y=T*z+d` coefficients in row-major order and preserves the coordinate order of both vectors. `compose` computes the ordered matrix contraction and both translation terms; `project` selects output coordinates without sorting. The Complex block expansion has rows `(1,0)`, `(0,1)`, `(0,-1)`, `(1,0)`, retaining the repeated coordinate and sign. Matrix dimensions, all original coefficients, temporary payload and arithmetic are checked against the caller's cumulative ledger.

`AffineMap::inverse` is the rational specialization of the exact map producer. It returns an `AffineInverse` containing the inverse map, exact nonzero determinant and ordinary portable bytes for both determinant and inverse witnesses. The shared `Cas::invert_reading_map` accepts an `ExactAffineMap`, proposes its determinant and adjugate under the caller ledger, and independently checks the complete right-inverse identity, including the translated origin. Squareness makes the checked right inverse two-sided. Empty square maps have determinant one. Singular determinants refuse as `ReadingSingular`; unknown whole-family nonsingularity refuses as `ReadingNonsingularity`. No sample or numerical center discharges a premise.

`Cas::exact_reading_map(context,(inputs,outputs),coefficients,offsets,budget)` retains Real scalar expressions as the native homogeneous matrix `[T,d;0,1]`. `Cas::constant_reading_map` imports `ExactConstant` entries through the same producer, including exact degree scale `Pi/180`. `compose_reading_maps` constructs ordered native matrix multiplication. These expressions extend the rational coefficient map fragment; there is one inverse algorithm and one checked matrix identity path, with rational import and export at its boundary. `ExactAffineMap::expression` exposes the original matrix syntax for equality, replay and retained identity.

The native matrix branch of `poly.jets-equal` rebuilds explicit Real matrices and ordered matrix products over the existing scalar rational-function coefficient algebra. Every matrix leaf must retain an explicit coefficient definition: products of bare declared matrix symbols retain `ReadingDefinition`, while unequal supported coefficient maps return `ReadingMismatch`. Scalar products commute only within an individual contraction. Original endpoints retain every denominator and definition, including invalid terms beneath zeros. Normalized inverse entries are proposals until the original matrix identity is checked. A `CheckedMapInverse` retains its inverse, determinant and two `VerifiedWitness` values; keep both witnesses with the map. `nonsingularity` checks `det(T)/d=1` and retains `d != 0`; the checker recomputes the determinant by exact formal elimination, independently of the producer's signed-minor algorithm. An internal formal pivot introduces no family premise. `witness` checks the complete inverse identity. Positivity and nonzero assumptions remain qualified witness hypotheses, and dropping one changes the expected replay judgment. The determinant producer uses bounded finite permutations and signed minors; budget exhaustion is a resource refusal, never a singularity claim.

Every new producer uses the caller's cumulative ledger and the store's intersected ceilings. Canonical coefficient reconstruction, ordered contraction, determinant permutations, normalization, condition derivation, checking and witness encoding retain their ordinary charges. Temporary coefficient arrays reserve payload before allocation, and failed map construction or inversion rolls back all graph records while retaining spent Work. Rational composition and affine reading proofs retain exact resource-boundary tests.

`Cas::select_entries` retains the exact source expression and declaration snapshot. `Cas::define_reading` constructs a transparent `Operator::AffineReading` with ordered operands `(declared symbol, exact source)` and the complete affine map. A Real scalar has one coordinate, a Complex scalar has `(real,imaginary)`, and a Real matrix has its logical column coordinates. The returned definition is the reading identity; the bare `Free` declaration alone supplies no equation. Physical adapters must retain the complete definition, selected source and context rather than resolving a reading by its display name.

`Cas::prove_reading_equality(context,left,right,budget)` reconstructs both complete reading chains over the same exact free-coordinate symbol and its ordered entries. It composes selections, rational affine definitions, Real/Imag parts, conjugation and transpose, then checks every coefficient and offset. Different free families refuse as `ReadingUnrelated`; disagreeing maps refuse as `ReadingMismatch`; an unsupported or omitted definition refuses as `ReadingDefinition` or loses the common family. Even a zero map must traverse its original source. The checker proves coefficient identity on the whole family; it does not infer structural relations from a center or from arbitrary asserted equations. An unstructured block does not gain repeated-coordinate constraints from a component reading.

This is the ordered affine fragment of the existing `poly.jets-equal` rule, with the same logical weight 4, primitive registry and cost policy. Its closed grammar is total on the declared coordinates, so the resulting scoped `Equality` has the `DefinedAndEqual` contract and no hidden domain residuals. Ordinary ordered congruence can lift the resulting equation through another reading. This reading-chain fragment has rational coefficients; native exact coefficient matrices use the separate ordered matrix branch of the same rule. General nonlinear coordinate readings remain outside the admitted map grammar.

`export_witness` retains both endpoints' complete original syntax closure: symbols and declaration snapshots, selected copies and order, every map and defining equation, the common free-coordinate declaration and the full context/domain. Ordinary `replay` reconstructs and checks it under an independent ledger against an independently built expected `Judgment`. A different repeated copy needs its own expected claim and freshly checked family proof, even when its composed coefficients agree. Changing a sign, order, extent, declaration, domain or defining equation cannot reuse the old claim. Partial-overlap clients project both readings to the corresponding common entries before asking for equality; comparisons of their unrelated components still refuse.

Ordered-reading proofs share complete graph statements within the caller's `Budget`. The key retains the exact context and declaration subgraphs, mathematical layer and space, relation and domain contract, residuals, explicit ordered premises, representation marker and the producer's primitive revision. Immutable canonical graph references establish subgraph identity only inside the producing store and rollback generation. A successful unconditional check retains its original proof root; a matching resource policy may cite that root and encode the same complete evidence without repeating coefficient checking. A changed context, stratum, premise, representation or revision has a different key. Another store or a rollback cannot reuse the citation. Independent replay continues to check every primitive and the complete expected judgment.

Fine dependency services share complete immutable canonical records on the same ledger. Repeated ordered-reading proof calls enable the same record sharing after the first call. Each hit still pays for key comparison, dependency traversal and output encoding; retained record and citation allowances count beside staged payload and are released when the request ledger is dropped. One-shot syntax exports and reuse-key construction do not enable record retention. Inside each canonical table, a ready descriptor keeps its full bytes while later minimum scans reuse them; child indices and table-local primitive indices remain fixed. Complete declaration snapshots already held by an inventory are copied directly into later bases with the same immutable header. Canonical witness bytes, primitive schemas and original evidence edges are unchanged.

Equal reading endpoints reconstruct and validate their original source once. A zero coefficient map still traverses an unsupported original divisor and refuses it. Public reuse tests check original proof and byte identity, fresh replay, independent-store separation, cumulative exact Work boundaries and warmed invalid-source refusal; crate tests cover every statement-key component and permanent invalidity of discarded proof identities after rollback.

`Cas::reading_dependencies(reading,budget)` and `Cas::witness_dependencies(witness,budget)` return a sealed `DependencyInventory`. Its immutable `DependencyContents` exposes every declaration in each retained header snapshot, every original selection and its ordered entries, every defining affine equation, and all retained context, domain, predicate, family, guarded-obligation, statement and proof records. The canonical record table is the same table used by witness export, with its existing schemas and no additional wire format. Public record indices refer only to that table and never authorize graph lookups. Inventory equality compares portable contents; fresh replay and a different local allocation order produce identical inventories. Witness extraction checks the retained statement, hypotheses and canonical bytes against the authenticated proof root; altered caches refuse as `DependencyWitness`, and foreign evidence retains `ForeignHandle`.

The structural inventory and its entry-read union answer different questions. Every original selection and equation remains in the closure, including unused coefficients and entries. To find reads, CAS composes the demanded output map through the retained affine definitions, selections, Real/Imag parts, conjugation and transpose, and records its exact nonzero input support at every named base. Thus the inventory of `v=x[0]` retains the whole definition of `x` while reading only its first entry. A whole state reading reads both entries. A scalar has one entry `(0,0)`; both Real coordinates of a Complex scalar refer to that entry. Unsupported semantic sources refuse as `ReadingDefinition`, so an incomplete inventory never authorizes disjointness. Complete declaration snapshots include declarations that have no demanded entries; a declaration alone is not an entry read.

Expanded Complex representation inventories compose each demanded map directly with its stored affine definition. The map composition still validates both operands, and the walk retains every original source and definition. Avoiding an intermediate identity composition, retaining complete canonical descriptors and charging request-key record probes reduce the complete 2×2 `(a,b,-b,a)` witness inventory to 507,193 Work. Proof construction pays 292 Work for 291 supplied drafts; the equality checks retain their semantic limits, and fresh replay costs 1,732 Work. The inventory requires 61,028 staged bytes and 23,380 output bytes, with exact `N` and `N−1` boundaries and cumulative Work checked by `expanded_representation_inventory_boundaries`. The staged boundary rises from 48,957 to 61,028 bytes while inventory Work falls from 629,931 to 507,193 because shared canonical records remain live within the request and their probes use request keys. Existing empty-shape inventories stay independent of their unused axes.

`Cas::dependency_selection_intersection` accepts an admitted selection write, and `Cas::dependency_entry_intersection` accepts a base handle and an explicit ordered list of distinct entries. Both return touched entries in logical column order. They authenticate the inventory's private store owner and every write handle before comparing the retained base identities. Another declared base is disjoint; a reused symbol with a changed snapshot or definition retains the named entry-base refusals. Duplicate and out-of-range raw writes refuse even on an unrelated base, while an empty write is valid. The inventory exposes no mutation or caller-supplied dependency constructor.

Inventory extraction reuses canonical table generation, exact map composition, coefficient validation and the existing rational arithmetic charges. Each additional view copy prepays its retained payload, each index lookup and membership scan prepays its compared entries, and canonical sorting prepays the square of its element count. A conservative meter includes canonical records, lookup descriptors, typed views, copied declarations/maps and growing index vectors; retained data reduces the temporary allowance of every nested encoding or composition. The same cumulative reservation is checked against staged and output payload ceilings. Write intersection charges selection validation or `n*(n+1)` raw-list validation, base lookup and key comparisons, `r*n` entry comparisons and `min(r,n)` output reservation; its result capacity is `8*min(r,n)` bytes. All four public operations have `N`/`N−1` Work, staged-payload and output-payload tests and preserve the graph on refusal. Proof, export and replay tests retain their exact cumulative Work boundaries.

`Cas::expression_reuse_key(context,expression,budget)` keys an original exact expression or defined reading under its complete mathematical context. It checks reflexivity to reconstruct definedness and denominator requirements, retaining conditional obligations rather than erasing them through normalization. `Cas::witness_reuse_key(witness,budget)` keys the original checked relation and every retained requirement, including discharged guards and qualified used hypotheses. Both use `wire_build::indexed_table`, the same canonical record machinery as dependency inventories and witness export; no second object encoding or lossy digest is introduced.

`ReuseKey::as_bytes` contains the canonical original relation, every declaration snapshot, context, domain and stratum, exact representation syntax, denominator premises, and the complete compiled primitive-version manifest. Proof derivation and local allocation order are excluded. Exact original syntax remains significant: a cancelled `C/C` and literal one have different keys, and a changed declaration of `C` changes the key for `1/C`. Equivalent keys from fresh stores compare equal; `Cas::validate_reuse_key` authenticates the private local owner and recomputes the complete bytes, so a foreign key still refuses as `ForeignHandle`. Each receiving store recomputes its own key. Altered local contents refuse as `ReuseKeyMismatch`. A key never establishes a numerical premise or authorizes a foreign handle.

Key construction charges original proof/condition checking where needed, witness-cache authentication, canonical tables, retained typed obligations, structural comparisons and encoded bytes against the caller ledger. Temporary tables, application copies and output bytes share retained-payload reservations. Expression-key publication is atomic; witness-key extraction and key validation are read-only. Work and staged, output and retained-payload boundaries are tested at `N` and `N−1` for all three operations.

The worked normalization in the public integration suite constructs `t_ref*S^(-1)*A*S` with `S=diag(5,1/10)`, `t_ref=1/2000` and `A=[[0,1/C],[-1/L,0]]` under explicit positive `L,C` premises. Its independent direct coefficient table is `[[0,1/(100000*C)],[-1/(40*L),0]]`. Both the equality and its complete reuse key survive fresh replay; changing the time reference, a state reference or an operator coefficient changes the key and rejects the old equality. The coordinate-lowering and symbolic-lowering steps in `docs/design/lc-resonance.md` must keep the map, nonsingularity and equality witnesses, full key and guards together. Numerical entry versions, precision/model choices and materialization lifetimes remain consumer responsibilities.

The region-bindings step in `docs/design/lc-resonance.md` can use entry coverage before publication, intersection positions to project overlap judgments, and dependency write intersections to invalidate every affected reading and proof. It must retain each exact base definition and inventory together with its own numerical entry versions. Heap values, versions, lifetime, allocating sponsorship and whole-base fallback remain outside CAS; a failed or unavailable fine inventory supplies no disjointness claim.

The worked public tests prove and replay the Complex block corner equation, both state components, partial overlaps, three pairwise readings through one family, conjugate-block transpose and ordered congruence. Value construction, selection composition, map composition/projection, graph admission, proof construction, export and independent replay have exact cumulative Work boundaries; temporary maps, retained graph payload and witness bytes have matching boundary checks. Construction charges ordered entries and encoded coefficient payload before copying; composition charges each contraction term and the existing rational arithmetic ledger, retaining live coefficients while nested arithmetic uses the remaining temporary allowance. CAS resource tests retain exact success and refusal boundaries.

## Ordered source Jacobians · `sec:cas:source-jacobians`

`jacobians::SourceCoordinates` declares ordered Real scalar source keys and explicitly fixed keys for one derivative family. Fixed keys contribute no columns and requesting one returns `JacobianFixedSource`; duplicate keys return `JacobianDuplicateSource`. Other declared scalars are held constant in each partial. This explicit contract does not change declaration headers or introduce numerical premises.

`Cas::source_jacobian_key` retains the original expression's canonical reuse records, declarations, context, domain, guards, denominator requirements, representation and proof revisions together with the ordered source/fixed contract. `Cas::source_jacobian` derives scalar partials under the caller's cumulative ledger, checks each through the existing derivative rules and replays the assembled theorem fresh. A scalar original may contain strict-real half powers; a matrix original with a root refuses, because its entries are normalized first. Unsupported grammar refuses; unresolved original definedness returns `JacobianDomain`. Refuted operands beneath zero still refuse, including requests with no source columns.

Real scalar originals produce one output row. Explicit Real matrices and ordered native matrix products flatten their outputs in logical column order; derivative columns follow the supplied sources. `SourceJacobian::representation` retains the ordinary original-to-explicit matrix equality, while `witness` proves the partials of that explicit output column. Keep both witnesses with the key: the representation retains original domains even when coefficient normalization proves a structural zero. Both use ordinary witness export and expected-judgment replay, with no additional proof wire format.

Construction, source validation, canonical key encoding, matrix expansion, normalization, derivative generation, checking and fresh replay share one ledger. Temporary arrays and retained key/witness buffers reduce nested payload allowances; failure rolls back graph records and retains spent Work. Numerical evaluation, operating points and invalidation of evaluated derivatives remain with the consumer in the symbolic-lowering step of `docs/design/lc-resonance.md`.

Separate positive `L` and `C` guards supply checked signs for `L*C`, `1/(L*C)` and `-1/(L*C)` through `Cas::prove_strict_sign`. Strict division in the coefficient reader requires a constant denominator in the coefficient algebra whose numerator and denominator are both proved nonzero on the exact region. Original divisor occurrences are checked before cancellation, so `q/q` cannot erase an unproved divisor. Scalar and rational-function coefficients are supported; variable polynomial divisors and unsupported tower inverses refuse. The mixed-root guard renders only rational monomial fractions, reuses the checked sign rules and transports the sign through a defined equality to the exact coefficient. An exact base projection also reaches the existing full family checker when there are no extra fibre coefficients; the family, lifted predicate tree, closed conditions and base-only dependencies still check. The positive product fact is explicitly weakened into the total context alongside root existence.

For the independent scalar product fixture, keying costs 30,105 Work. Its staged, retained and output payload boundaries are pinned by the public tests. Derivative construction costs 352,614 Work, with boundaries 50,008/21,558/9,304 bytes. Public tests exercise every boundary at `N` success and `N−1` refusal, including prior cumulative Work and rollback. Empty matrix tests pin constant costs independently of an unused literal axis.

`SourceJacobianCache::get_or_derive` retains one sealed derivative per local exact key and returns a borrow of that same witness. Cache hits authenticate local handles, compare full key bytes and perform no expression, condition, derivative or proof traversal. One retained entry costs `max(old_key_bytes,new_key_bytes)+1` Work to compare, with no arithmetic or condition steps. Key construction is separate and should be hoisted by the consumer. Foreign-store keys refuse; a receiving store rebuilds its own key and witness. Changed sources, fixed declarations, guards or declaration snapshots cannot reuse the old theorem. Operating points and evaluated derivative versions remain outside CAS.

`Cas::compose_reading_jacobian` substitutes `JacobianReadings` into a common ordered vector of declared scalar source entries. The exact affine map retains its original coefficients, offsets and domains; reading variables and source variables are disjoint, and map coefficients that refer to readings refuse as `JacobianReadingCycle`. A matrix/state adapter supplies scalar entry keys in logical order, so the state entries and a component reading can use repeated rows over the same sources. Direct source appearances contribute identity rows. Source-dependent map coefficients are differentiated too.

The chain-rule producer proposes outer and inner partial matrices, then the existing matrix equality checker proves their ordered product equal to a directly checked source Jacobian. The proposals are not proof premises. `ComposedJacobian` retains the original expression key, original map equality, directly proved derivative and composed-equals-direct theorem, all under one cumulative ledger; both equality witnesses replay fresh. Keep the entire bundle to retain domains of original map operands even if a reading is unused. No numerical sample supplies a zero, coefficient, sign or domain premise.

The product fixture pins cache-miss Work at 353,317 and a one-entry hit at 2,581; the hit performs zero arithmetic and condition steps. Miss staged/graph/output boundaries are 58,992/21,558/25,616 bytes; hit staged/output boundaries are 25,616 bytes and it allocates no graph payload. The varying-coefficient composition fixture costs 780,439 Work, with 77,966/20,714/42,176-byte staged/graph/output boundaries. Every new operation has cumulative `N`/`N−1` checks and atomic refusal tests. Per-witness checking, fresh replay, bytes and primitive counts are pinned separately in `src/jacobians/metrics.rs`.

`Budget::with_retained_payload(bytes,location,callback)` reserves caller-owned live buffers while nested CAS operations use the same cumulative ledger. It lowers only the staged-payload allowance, restores prior limits on every ordinary success or error return, and retains all callback Work. Nested reservations compose; an oversized reservation returns named `StagedPayloadBytes` exhaustion before invoking the callback and leaves the ledger unchanged. The callback can preserve a consumer-specific error type through `From<Fault>`. The wrapper performs no traversal or allocation and charges no additional Work. Exact staged and cumulative Work boundaries, nested allowances, and restoration after both result paths are public-contract tests.

`Cas::prove_strict_sign(context,subject,budget)` proposes a finite sign derivation from exact rational constants and strict ancestor-region guards. Positive guards on negated factors express negative signs. Products, strict quotients, reciprocals, negation and positive integer powers retain the original operands; unsigned or zero factors and merely nonnegative denominator guards return `StrictSignUnavailable`. The existing ordered-field checker reconstructs every inference, and ordinary expected-judgment replay retains both the declaration frame and all regional premises. It performs no sampling or general sign search. Proposal arrays reserve a conservative `256*unfolded_nodes+512` staged bytes while nested traversal and proof checking use the remaining allowance. All visits and existing proof/encoding charges share the caller's cumulative ledger; failures publish no graph records.

The negative reciprocal sign fixture requires exactly 32,877 Work, 24,032 staged bytes, 9,777 graph-payload bytes and 825 output bytes. Each ceiling is exercised at `N` and `N−1`, including prior Work and atomic rollback. Sixteen independent integer-sign cases cover positive, negative and mixed factors with fresh expected-judgment replay; their producer/replay Work and canonical lengths are pinned in `tests/integration/strict_sign.rs`.

The coefficient transport fixtures pin strict quotient reading at 5,035 Work and 3,720 staged bytes, derived root-guard construction at 12,369 Work and 10,510 staged bytes, and reciprocal-square construction at 9,531 Work and 9,562 staged bytes, each at `N` and `N−1`. A checked `Positive(L*C)` premise feeds the existing native case recipe for the original determinant equality; the 2,479-byte witness uses 6,428 generation Work, 245,466 checking Work and 2,479 fresh-replay Work. The expected coefficient expression is built independently of the reader.

## Guarantees and refusals · `sec:cas:guarantees`

Construction preserves exact syntax, sorts, scopes and original occurrences, and rolls back a failed publication without refunding spent work. Sharing mathematical syntax never merges distinct original uses. A coverage receipt proves that all operands were visited; it proves neither their physical validity nor their mathematical definedness. Operands beneath zero multiplication and cancellation still participate in checks.

The proof kernel is closed and versioned. Callers may propose untrusted certificates and derived recipes, but cannot register an arbitrary trusted callback. A witness retains its complete context, statement, space, region, qualified hypotheses and residual obligations. Cancellation of `x/x` keeps `x != 0`; a conditional result cannot hide that premise. A selected root, a region annotation or a constructor alone supplies no existence or completeness theorem.

Portable `NRZCAS05` replay re-admits syntax, rechecks every primitive, verifies canonical bytes and compares the complete expected claim. `Cas::replay_answer` checks one presentation closure and obtains its matching reachable coverage without replaying shared applications twice. Both returned witnesses publish atomically. A different valid theorem still fails the caller's expected target. Old wire versions, changed premises, missing dependencies, foreign handles, malformed scopes and resource exhaustion refuse explicitly.

`VerifiedWitness::exported_byte_len` reports the exact canonical export length without allocation or traversal. `Cas::export_witness` checks that many staged, witness and output bytes before allocating the copy, and charges one Work per copied byte on the caller's cumulative ledger. A staged refusal leaves usage unchanged. Retained exported buffers compose through `Budget::with_retained_payload`; the query measures serialized bytes, not the complete in-memory witness footprint. Public tests cover scalar, conditional and empty-matrix witnesses, exact Work and payload boundaries, retained buffers and foreign-store refusal.

Search producers are bounded proposals, with separate cumulative generation and checking ledgers. Exact `N` success and `N−1` refusal are part of their contract. Failed exploration is not a theorem of impossibility; an unfinished search does not prove there is no better route. Logical search cost is distinct from measured runtime and from mathematical witness authority.

**Rule (Supplied premise ownership)** · `rule:cas:supplied-premise-ownership`

Typed supplied proofs and ordinary application records check the primitive's declared premise shape before sizing or copying evidence; dependent shapes remain bounded by the active `ProofNodes` ceiling. Both routes sum `application_bytes` for every premise occurrence, reserve that aggregate before the first owned copy, and retain it through checking and publication. Repeated references own repeated payloads. The sizing pass charges Work and any exact certificate arithmetic on the caller's ledger; its cost is separate from the subsequent copy. Every return restores the caller's retained allowance (`test:crate:supplied-premise-surplus-slots`), (`test:crate:supplied-premise-variable-bound`).

The complete surplus integration proof refuses before any premise copy at 39 cumulative Work; the isolated ordinary record refuses at 1,329. With 37 prior Work, 113 retained caller bytes and a 576-byte transaction checkpoint, a 4,408-byte premise succeeds at 170,099 staged bytes and refuses at 170,098. Two references require 174,507/174,506 bytes, an additional complete premise payload. Their one-below faults report a 159,545-byte effective allowance against 159,546 bytes of univariate scratch. Supplied/decoded successful Work is 1,706,063/1,760,913 for one occurrence and 1,742,062/1,797,428 for two; refusal prefixes are 1,105,016/1,159,866 and 1,140,997/1,196,363. An aggregate-only two-occurrence refusal at 9,504 staged bytes copies nothing, consuming 36,273/91,639 Work. Both allocation orders preserve full rollback snapshots and canonical witness bytes (`test:crate:supplied-premise-single-payload`), (`test:crate:supplied-premise-repeated-payload`).

## Current scope and limits · `sec:cas:scope`

Implemented services include bounded equality/simplification, polynomial expansion, scalar derivatives and ordered Jacobians, rational square-free layers, native piecewise and finite boundary/split/germ calculus, and the documented distribution fragment. Solving includes complete symbolic Complex cubics with radical presentation, Real cubics with radicals or counted Real cells, and explicit Real-base/Complex-fibre pieces. Original declarations, degree drops, strict divisors and exact contexts remain part of each claim.

General higher-degree radical discovery, arbitrary nonlinear systems, general analytic branches and the represented `root.isolate` and `solve.local-branch` schemas remain unavailable. The available Real cell checkers do not make those separate schemas executable. A requested Real radical presentation can refuse while preserving independently checked coverage. No symbolic service evaluates physical quantities, floating spectra or numerical π constants.

The design permits several symbols to read the same floats through checked related bindings: for example a Complex block and a Real corner, or the state `(v,i)` and its components. CAS now proves the exact affine reading relations and replays their complete scoped witnesses; it never allocates those floats. The original one-symbol-owner homogeneous baseline is historical. Current matrix reading coverage admits proved shared views, while unrelated overlaps still refuse; bindings and matrix retain the supported native LC operator/root, quantity covariance and certified π consumers described in the route table in `docs/design/lc-resonance.md`. General mapped/copied/overlapping statistical composition and arbitrary root moment companions remain open. CAS exact syntax and proofs authorize only their checked relations; numerical admission, publication and scoped allocation inventories remain with the corresponding matrix owners.

## Testing · `sec:cas:testing`

Independent integer, rational, factor and sign oracles check exact results. Fresh receiving stores rebuild the expected original judgment before witness replay; mutation tests change source, sort, scope, domain, premise, wire bytes and coverage. Budget tests pin exact work, payload and witness boundaries, including cumulative complete-answer replay. Public lifecycles cover construction, original walks, solving or calculus, export and independent replay. Static inspection is not execution evidence; the verification gate also runs strict Clippy, workspace tests, rustdoc and documentation checks.

Place each test in the outermost layer that can express its assertions. A unit test stays inline under `#[cfg(test)] mod tests` only when it needs a value private to that module. It builds its own setup and never imports the harness. A crate test needs crate-internal access and lives in `src/tests/`, with one file per concern and a `#[cfg(test)] mod tests;` declaration in `src/lib.rs`. An item visible as `pub(crate)` is not module-private. Public tests live under `tests/`.

Public tests use only the crate's public API. `tests/conformance/` checks documented laws, refusals, boundaries, resource limits and determinism. `tests/integration/` exercises complete client computations and proof lifecycles across capabilities, such as constructing a graph, obtaining coverage, searching or differentiating, exporting a witness and replaying it in a fresh store. Classify a test by its principal question or worked flow; setup calls and replay helpers alone do not determine its kind.

Both directories are modules of the single `tests/public.rs` target, with one file per concern. `cargo test -p nrz-cas` includes them without feature flags; `cargo test -p nrz-cas --test public conformance::` and `cargo test -p nrz-cas --test public integration::` select the two public kinds. Both kinds retain the inventory area `integration`, with one existing acute-accent label as each test's final documentation line and a hyphenated function-name slug.

The shared public harness lives in `src/testing/`, included through the private `src/testing/public.rs` entrypoint by source path. Its `test_api` alias refers to the ordinary public library, and it includes no crate-only fixture. Each harness file documents which test binaries compile it. Helpers are absent from ordinary library builds and rustdoc, and the access route adds no feature or dependency. The default, graph, proof and derivation budget profiles remain distinct; test-specific refusal limits stay explicit. Shared setup preserves admission batches, original occurrences, independent oracles and fresh-ledger boundaries. The square-free fixture accepts only a discharged `Proved` result.

The library test binary privately includes `src/testing/mod.rs`, which composes shared public basics and crate-only frontier and frozen-search fixtures. `src/testing/common.rs` is compiled in both binaries. Crate-only fixture files are never reachable from the public entrypoint.

The linter derives each inventory area from the test's location: inline unit tests carry `test:unit`, crate tests under `src/tests/` carry `test:crate`, and public conformance and integration tests carry `test:integration`. Every label is the final documentation line and keeps its acute-accent delimiters.

## Ordinary decision-membership baseline · `sec:cas:decision-baseline`

The certified-decision design in `docs/design/decision-nodes.md` requires two checked lemmas before a computed enclosure may supply a membership fact. The ordinary baseline admits a local frame restricted to the worked rational box, checks its assumed `ctx.hypothesis` membership, and runs `Task::Select` on that frame. Each fixture uses one native association with literal value three to isolate membership and selection costs; it proves no enclosure origin, integer option range, complete sign partition or seven-chart phase partition. The upper-left rectangle currently reaches `PendingPremise` in the exact region partition checker.

|Fixture and lifecycle|Work|Minimum staged bytes|Minimum retained ceiling|Added graph bytes|Witness bytes|
|---------------------|----|--------------------|------------------------|-----------------|-------------|
|Integer membership|1,095|20,816|14,095|2,055|783|
|Integer selection|893,364 generation; 905,199 checker|169,741|29,303|7,294|1,610|
|Negative-sign membership|1,095|20,848|11,645|2,055|785|
|Negative-sign selection|684,463 generation; 690,159 checker|168,496|23,047|7,240|1,391|
|Upper-left membership|1,127|33,120|18,188|2,079|1,193|
|Upper-left pending selection|208,764 generation|30,665|27,205|2,510|None|

The integer box is `[203/64,205/64]` inside `[3,4)`, the sign box is `[-301/4,-299/4]`, and the upper-left rectangle is `[-7/4,-5/4] × [1/4,1/2]`. Retained ceilings include existing fixture syntax; they are distinct from added graph payload. Generation includes the optional response envelope, with an exact Work boundary for retaining that envelope. Checker Work has its own allowance. Pending selection retains a request record but no selection witness. Each admission call rolls back its own refused graph changes, while earlier successful calls and spent Work remain retained. Witness export checks its byte allowance before spending Work.

Independent public tests pin the costs (`test:integration:decision-baseline-costs`), cumulative admission and prior usage (`test:integration:decision-baseline-admission-boundaries`), separate selection resources (`test:integration:decision-baseline-selection-boundaries`) and atomic export refusal (`test:integration:decision-baseline-export-boundaries`). Every permanent resource boundary uses the measured literal N and N−1; the disposable measurement searches are absent. These measurements supply no certified-membership kind, origin checker or new primitive authority.

## Pure rational case cuts · `sec:cas:decision-cuts`

**Rule (Exact cut coordinate inventory)** · `rule:cas:decision-cut-coordinates`

`Cas::check_case_cut(&CaseCut,&mut Budget)` checks whether a rational box lies in an existing native association and its case domain. `CaseCut` retains exact function and association handles, ordered `CoordinateInterval` records and an optional `IntegerCellRange`. Coordinates are distinct closed Real or Integer declarations under the exact case header; an Assignments box includes every declared Real and Integer coordinate. Integer endpoints must be integral and ordered, ensuring a nonempty lattice interval; fractional endpoints refuse instead of rounding. Reversed intervals, missing axes, foreign handles, changed headers and an association absent from the function refuse (`test:integration:integer-coordinate-cut-boxes`), (`test:integration:decision-cut-identities-and-boxes`). This pure check retains no proof authority (`rule:cas:decision-cut-lifecycle`).

**Rule (Exact mixed affine cut grammar)** · `rule:cas:decision-cut-grammar`

The checker reconstructs dense affine coefficients for rational literals, coordinates, explicit `IntegerEmbed`, negation, addition, subtraction, multiplication by a constant and division by a nonzero constant. Sign-directed extrema retain strict boundaries, equality and nonzero; affine Integer ranges compare the exact lower and upper differences. This proves mixed floor boxes for both nonnegative and bounded indices (`test:integration:integer-coordinate-cut`), while original nonlinear Integer operands still refuse (`test:integration:integer-coordinate-cut-nonlinear`). Total Boolean and native region constructors use conservative whole-box truth; a union succeeds when one member covers the box. Explicit embeddings preserve operand sorts (`rule:cas:integer-case-results`), and cut success supplies no projected family cover (`ex:cas:integer-case-family-boundary`).

**Example (Mixed cut ownership boundaries)** · `ex:cas:integer-coordinate-cut-costs`

The nonnegative, bounded `[0,5)` and parameter-bounded mixed floor boxes cost 21,006/59,680, 27,300/61,500 and 39,266/74,532 Work/staged bytes respectively. Literal `N`/`N−1` tests retain prior Work, leave graph occupancy unchanged on success or exhaustion, and succeed with zero output and retained-payload capacity (`test:integration:integer-coordinate-cut-boundaries`). Parameter boxes check both Integer endpoints over every supplied assignment (`test:integration:integer-coordinate-cut-parameters`); no cache or proof is published (`rule:cas:decision-cut-lifecycle`).

**Rule (Integral rational case cut)** · `rule:cas:decision-cut-integer`

An integer-cell question requires an `Integer`-sorted rational arm literal n, membership of n in the supplied exact integer range, and `n <= lower <= upper < n+1` on the named Real coordinate. Missing range endpoints are exact absent bounds. An integral Real arm refuses with `DecisionIntegerRange`; the case result keeps its declared Integer sort (`test:integration:decision-cut-integer-result`), (`rule:cas:integer-case-results`). The checked finite partition interface authenticates the declared option/range association before a cut is reused under that contract (`rule:cas:decision-partition-integer`).

`DecisionBoundaryIntersection` reports a box without uniform established membership; `DecisionOutsideRegion` reports uniform exclusion. Malformed boxes and option/range mismatches have distinct typed codes. Unsupported predicates, named provenance, nonlinear syntax, variable divisors, placements and non-rational cuts return `UnsupportedCertificate`. An exact separating lemma for a non-rational boundary remains unsupported by this subset. A finite radius or inward-rounded endpoint has no enclosure authority here; the missing enclosure-origin checker must establish that the original target belongs to the supplied box.

**Rule (Pure case-cut lifecycle)** · `rule:cas:decision-cut-lifecycle`

The operation leaves graph occupancy unchanged on success and refusal, returns no witness or hypothesis, and uses no cache. It charges its own traversal and exact arithmetic on the caller's cumulative ledger, retaining spent Work on refusal. The input box and dependency plan reserve staged bytes before allocation. Completed coefficient vectors reserve their measured rational payload, while one new vector and bounded scalar scratch reserve the component-ceiling bound; retained graph and output bytes are zero. The existing formal register, primitive manifest, wire format and ordinary selection route are unchanged. Certified local introduction and portable replay are separate consumers of these prerequisites (`rule:cas:decision-partition-authority`), (`def:cas:decision-introduction-contract`).

Independent cut fixtures cover integer cells (`test:integration:decision-cut-integer-cell`), all three sign regions (`test:integration:decision-cut-sign-regions`), the upper-left chart and owned real axis (`test:integration:decision-cut-phase-chart`), affine cancellation and coordinate extrema (`test:integration:decision-cut-affine-predicates`), unsupported certificates (`test:integration:decision-cut-unsupported-certificates`), exact identities and box shape (`test:integration:decision-cut-identities-and-boxes`), scope and domain (`test:integration:decision-cut-scope-and-domain`) and the read-only lifecycle (`test:integration:decision-cut-read-only-lifecycle`).

The integer, sign and upper-left cut fixtures have literal measured resource boundaries under the unchanged rational component ceilings:

|Cut fixture|Work|Minimum staged bytes|Added graph bytes|Output bytes|Cache calls|
|-----------|----|--------------------|-----------------|------------|-----------|
|Integer cell|11,589|51,736|0|0|0|
|Negative sign|4,725|47,728|0|0|0|
|Upper-left chart|9,310|54,992|0|0|0|

The staged figures are conservative allowance thresholds, not allocator measurements. Exact N/N−1 tests cover Work and staging, one unit of prior Work, a retained input byte and restoration of temporary limits (`test:integration:decision-cut-resource-boundaries`). Repeating a cut costs the same Work on the cumulative ledger; an exhausted third attempt leaves usage and graph occupancy unchanged (`test:integration:decision-cut-cumulative-ledger`). These are cut-only costs and exclude target enclosure replay, partition admission and certified-membership introduction.

## Checked finite decision partitions · `sec:cas:decision-partitions`

**Definition (Checked finite decision contract)** · `def:cas:decision-partition-contract`

`CasePartition` identifies one immutable native function, ordered Real coordinate handles and an optional finite `IntegerCellRange`. `Cas::check_case_partition(&CasePartition,&mut Budget)` checks the complete actual association inventory and returns a privately constructed `CheckedCasePartition` only after finite partition admission (`rule:cas:decision-partition-admission`). Its `contract()` method borrows the retained exact input and `retained_bytes()` reports the conservative logical ownership bound.

**Rule (Finite decision partition admission)** · `rule:cas:decision-partition-admission`

The checker validates the case domain, exact header and closed scope, every ambient Real coordinate and every original predicate operand. It reconstructs rational affine coefficients and accepts each comparison only when at most one coordinate coefficient remains after exact cancellation. Sorted rational cuts induce a finite Cartesian partition into open intervals, rays and singleton boundaries. Every cell inside the nonempty declared domain must have exactly one option; every cell outside it must have none. Native Boolean region constructors combine these total predicates. This checks explicit boundary ownership, complete cover and pairwise disjointness for the retained contract (`def:cas:decision-partition-contract`), including the sign trichotomy and all seven phase-chart regions.

**Rule (Finite integer decision family)** · `rule:cas:decision-partition-integer`

An integer partition declaration requires both finite integral endpoints and exactly one matching Real coordinate. Admission checks each original `Integer`-sorted option literal, its exact half-open unit cell and equality of the case domain with the declared range, in addition to complete partition admission (`rule:cas:decision-partition-admission`). The five-cell fixture declares `[0,5)`; replacing all its Integer results by integral Real values refuses (`test:integration:decision-partition-rejects-real-options`). The result is an Integer; a parametric or unbounded family still requires a separate cover lemma (`test:integration:decision-partition-integer-contract`), (`rule:cas:integer-case-results`).

**Rule (Finite partition refusals)** · `rule:cas:decision-partition-refusals`

Removing any partition member, including zero or an owned phase axis, refuses with `CoverageHole`; overlaps refuse with `DecisionPartitionOverlap` even when the arm values agree. `DecisionPartitionOutsideDomain` refuses an option extending beyond the domain, and empty domains refuse. These follow from the exhaustive ownership test (`rule:cas:decision-partition-admission`). Oblique affine comparisons, nonlinear predicates, non-rational cuts, variable divisors, partial or named predicates, placements and scope transports remain `UnsupportedCertificate` or a scope refusal; none acquires authority from its name or from an unreachable Boolean branch.

**Rule (Sealed partition reuse)** · `rule:cas:decision-partition-reuse`

A caller retains one `CheckedCasePartition` per immutable case revision (`def:cas:decision-partition-contract`). `Cas::check_partition_cut(&CheckedCasePartition,&CaseCut,&mut Budget)` checks the same store, function, ordered axes and integer range, then checks the current box cut. It does not reconstruct the complete partition. Explicitly calling `check_case_partition` again performs and charges another full check; there is no global or ledger cache, and no cache hit or miss. Handles share immutable graph syntax, while the returned value owns its coordinate vector and integer bounds. Reuse retains that contract throughout the current cut calculation (`rule:cas:decision-cut-lifecycle`).

**Rule (Partition authority boundary)** · `rule:cas:decision-partition-authority`

The sealed partition is a prerequisite calculation, not a `VerifiedWitness`, local hypothesis or portable cover lemma. It cannot enter case elimination. The separate certified introduction reconstructs partition, cut, closed target replay and source equalities before retaining a membership frame (`def:cas:decision-introduction-contract`), (`rule:cas:decision-certified-frame`). General input-family interval replay and matrix kernel origins remain unsupported (`rule:cas:decision-enclosure-refusals`); the separate closed scalar subset uses (`rule:cas:scalar-kernel-certificate`). A negative cut alone still leaves the original reciprocal premise open (`test:integration:decision-partition-no-membership-authority`).

**Procedure (Finite partition conformance)** · `alg:cas:decision-partition-conformance`

Independent public tests cover complete examples (`test:integration:decision-partition-complete-examples`), every missing member (`test:integration:decision-partition-missing-members`), overlap and domain ownership (`test:integration:decision-partition-overlap-and-domain`), integer declaration mismatches (`test:integration:decision-partition-integer-contract`), sealed reuse (`test:integration:decision-partition-qualified-reuse`), unsupported or undefined predicates (`test:integration:decision-partition-total-predicates`), rational shifted boundaries and exact cancellation (`test:integration:decision-partition-affine-boundaries`), native Boolean regions (`test:integration:decision-partition-boolean-regions`), coordinate identity (`test:integration:decision-partition-coordinate-identities`) and the absence of membership authority (`test:integration:decision-partition-no-membership-authority`). These exercise the exact admission and refusal rules (`rule:cas:decision-partition-admission`), (`rule:cas:decision-partition-refusals`).

**Example (Finite integer partition costs)** · `ex:cas:decision-partition-integer-costs`

Five integer cells over `[0,5)` require 160,532 Work, 77,288 staged bytes and 524 returned bytes for admission, with 13 exact cells. Reusing that contract with the worked cycle box costs 22,757 Work and 58,076 staged bytes. These are the finite integer declaration and reuse lifecycles (`rule:cas:decision-partition-integer`), (`rule:cas:decision-partition-reuse`), pinned by literal resource tests (`test:integration:decision-partition-resource-boundaries`), (`test:integration:decision-partition-reuse-boundaries`).

**Example (Sign partition costs)** · `ex:cas:decision-partition-sign-costs`

The sign trichotomy requires 17,073 Work, 52,332 staged bytes and 192 returned bytes for admission, with three exact cells. Reusing that contract with the worked negative box costs 5,392 Work and 47,920 staged bytes. These are the complete admission and reuse lifecycles (`rule:cas:decision-partition-admission`), (`rule:cas:decision-partition-reuse`), pinned by literal resource tests (`test:integration:decision-partition-resource-boundaries`), (`test:integration:decision-partition-reuse-boundaries`).

**Example (Phase partition costs)** · `ex:cas:decision-partition-phase-costs`

The seven phase charts require 46,833 Work, 67,112 staged bytes and 256 returned bytes for admission, with nine exact Cartesian cells. Reusing that contract with the upper-left rectangle costs 10,374 Work and 55,248 staged bytes. These are the complete admission and reuse lifecycles (`rule:cas:decision-partition-admission`), (`rule:cas:decision-partition-reuse`), pinned by literal resource tests (`test:integration:decision-partition-resource-boundaries`), (`test:integration:decision-partition-reuse-boundaries`).

**Rule (Finite partition resource ownership)** · `rule:cas:decision-partition-resources`

Work and staging cover traversal, total affine reconstruction, exact cuts, cell ownership and retained copies. Returned and caller-retained bytes are the same bound; added graph bytes and reuse output are zero. Reuse staging includes the retained contract plus the full current box-cut scratch (`rule:cas:decision-partition-reuse`). These thresholds are conservative accounted bounds, not allocator measurements. Literal N/N−1 tests pin admission Work, staging, output and Cartesian cells, prior Work and one retained input byte (`test:integration:decision-partition-resource-boundaries`); reuse Work, staging and cumulative exhaustion (`test:integration:decision-partition-reuse-boundaries`); and combined admission/reuse with atomic refusal and a widened box (`test:integration:decision-partition-atomic-lifecycle`). No permanent test searches a byte threshold, and spent Work remains spent on refusal.

**Definition (Closed rational enclosure contract)** · `def:cas:decision-enclosure-contract`

`nrz_cas::decision::RationalEnclosure` names the original `target`, exact `context`, that context's actual `input_family`, rational `lower` and `upper`, and an `EnclosureOrigin`. `ExactRational { expression, value }` proposes an exact rational result; `PiBound { expression, certificate }` supplies the independent constant theorem of (`rule:cas:pi-machin-certificates`). Both require the identical original expression. `ScalarKernel` carries the scoped closed law records of (`rule:cas:scalar-kernel-certificate`). `Cas::check_rational_enclosure` returns the same sealed `CheckedRationalEnclosure` retaining the complete contract, constant theorem dependency where applicable, and logical ownership bound. Context identity remains part of the contract even though a closed target needs no input assumption (`test:integration:decision-enclosure-qualified-family`).

**Rule (Closed original-expression replay)** · `rule:cas:decision-enclosure-replay`

The checker delegates to `ExactConstant::from_expression`, which inspects every original operand, establishes finite-real divisor domains before normalization and independently checks equality to the normalized result. `ExactRational` requires an exactly rational result equal to its candidate; exact cancellation such as `Pi/Pi` needs no constant bound (`test:integration:decision-enclosure-named-constant-boundary`). `PiBound` independently validates the finite Machin certificate, or cites its byte-identical store-local judgment under (`def:cas:pi-bound-cache`), and propagates closed rational intervals through normalized negation, addition, subtraction, multiplication, division, integer powers and the checked square-root extension of (`rule:cas:constant-square-root-enclosures`); every interval divisor must exclude zero (`test:integration:decision-pi-closed-targets`). Both routes check containment in the requested box, with no floating comparisons (`rule:cas:pi-machin-certificates`).

**Rule (Closed replay refusals)** · `rule:cas:decision-enclosure-refusals`

Foreign replay handles, another target and a false rational result refuse (`test:integration:decision-enclosure-original-target`); reversed or excluding boxes refuse (`test:integration:decision-enclosure-false-boxes`); substituting a wider input family refuses (`test:integration:decision-enclosure-qualified-family`). Empty scalar records, `MatrixKernel` and `Unverified` origins return `UnsupportedCertificate` at their respective checkers (`test:integration:decision-enclosure-unsupported-origins`), (`test:integration:kernel-origin-baseline`). A hidden zero divisor remains `RefutedDomain` even under multiplication by zero or quotient cancellation (`test:integration:decision-enclosure-hidden-domain`). Free inputs, including a canceled free input, remain unsupported (`test:integration:decision-enclosure-free-input-boundary`); the scalar checker separately refuses a nominal singleton offered for a varying coordinate on `[1,2]` (`test:integration:decision-kernel-nominal-coverage-refuses`).

**Rule (Closed enclosure authority)** · `rule:cas:decision-enclosure-authority`

The sealed enclosure checks the supported closed target on the exact retained family; it establishes neither family nonemptiness nor context consistency. Alone it creates no witness, local frame, hypothesis or portable proof, and cannot connect a closed target to a separate case coordinate (`test:integration:decision-enclosure-no-membership-authority`). A separate `DecisionIntroduction` requires exact source equalities and a complete partition before introducing certified membership (`def:cas:decision-introduction-contract`). The admitted π remainder theorem is independently checked; free-input interval arguments and matrix origins remain unsupported (`rule:cas:pi-machin-certificates`), (`test:integration:decision-enclosure-unsupported-origins`). Closed scalar records retain the same limited prerequisite authority (`rule:cas:scalar-kernel-certificate`).

**Example (Closed rational decision targets)** · `ex:cas:decision-enclosure-examples`

The original driven expression `1000*(1/40)-1/(1000*(1/100000))` normalizes exactly to −75 inside `[−301/4,−299/4]`; the nominal phase components −3/2 and 3/8 pass their boxes (`test:integration:decision-enclosure-closed-examples`). The actual LC target `10/Pi` now replays inside `[203/64,205/64]` through the checked π interval `[640/205,640/203]` (`test:integration:decision-pi-closed-targets`). The complete LC enclosure costs 57,923 Work and returns 1,336 logical bytes, with literal N/N−1 and prior-Work boundaries (`test:integration:decision-pi-costs`), (`test:integration:decision-pi-resources`). Supplying only the rational candidate 51/16 still refuses before publication; a missing, inward, nominal-only or too-wide π certificate cannot prove the target box (`test:integration:decision-pi-refusals`).

**Example (Closed sign replay costs)** · `ex:cas:decision-enclosure-sign-costs`

Replaying the original driven rational expression costs 53,682 Work, 29,187 staged bytes, 5,696 temporary private-graph payload bytes and 800 returned/retained bytes. The caller's graph remains unchanged. These are complete original-target replay costs for the sign reference (`ex:cas:decision-enclosure-examples`), pinned at literal N/N−1 boundaries (`test:integration:decision-enclosure-resource-boundaries`).

**Example (Closed phase component replay costs)** · `ex:cas:decision-enclosure-phase-costs`

The nominal real component −3/2 costs 8,807 Work and the nominal imaginary component 3/8 costs 9,383 Work. Each separately requires 22,856 staged bytes, 1,539 temporary private-graph payload bytes and 792 returned/retained bytes. These measurements authenticate the original component targets (`ex:cas:decision-enclosure-examples`); they exclude a Complex projection theorem, joint retained-result storage and chart introduction. Each boundary is pinned independently (`test:integration:decision-enclosure-resource-boundaries`).

**Rule (Closed replay lifecycle accounting)** · `rule:cas:decision-enclosure-resources`

The caller's cumulative ledger pays for retained request ownership, bounded rational scratch, temporary exact-constant graph construction, original-domain checking, normalization equality, endpoint comparisons and copying the returned contract. The returned ownership excludes shared source syntax; temporary private graph payload is distinct from new caller graph bytes, which are zero. No cache is consulted. Work stays spent on refusal and temporary limits are restored; literal tests cover prior Work, one retained input byte, repeated replay and exhausted replay with unchanged graph occupancy (`test:integration:decision-enclosure-resource-boundaries`), (`test:integration:decision-enclosure-cumulative-ledger`).

**Assumption (Certified region membership)** · `assum:cas:hyp-certified-region-membership`

Formal hypothesis `hyp.certified-region-membership`, version 1. The exact source family belongs to the selected option under a retained checked introduction. Required premises: Exact introducing context and slot, partition, replay, cut and coordinate-to-target equality proofs with their used source hypotheses. Standing: Hypothesis; every undischarged use remains conditional.

**Theorem (Enclosure membership introduction)** · `thm:cas:decision-enclosure-membership`

Formal schema `decision.enclosure-membership`, version 1. Exact target enclosures and box inclusion establish membership in the declared option. Required premises: Complete partition, exact original-target replay, cut and ordered coordinate-to-target equalities on the whole source family, retaining every used hypothesis. Standing: Lemma; instances are CAS-checked.

**Definition (Checked decision introduction contract)** · `def:cas:decision-introduction-contract`

`DecisionIntroduction { partition, cut, enclosures }` is the untrusted payload of `Certificate::Decision`, checked by `Primitive::RegionDecide`. Its expected conclusion is `Statement::Subset` from the exact source family's region to the actual selected association region. Ordered proof premises establish each coordinate equal to its closed target by a `DefinedAndEqual` equality or an exact `Equal` predicate fact on that whole family. The source context, endpoints, ordered axes, case and integer declarations must agree. Every premise is discharged relative to its retained hypotheses; full partition, cut and original-target replay run before proof publication (`thm:cas:decision-enclosure-membership`), (`test:integration:decision-introduction-rejects-incomplete-evidence`).

**Rule (Certified local frame and proof identity)** · `rule:cas:decision-certified-frame`

`ContextDraft::Certified { parent, region, introduction }` accepts only the exact earlier checked decision proof. Its local membership slot zero classifies as `CertifiedRegionMembership`; ordinary `ContextDraft::Local` remains `RegionMembership`. Admission retains the introduction dependency and interns by its full proof identity, including the source proofs. Identical frames reuse their existing record, while different source proof roots remain distinct (`test:integration:decision-certified-proof-identity`). Source assumptions survive membership use, wire replay and `Cas::proof_citations`; `ProofCitation::auxiliary_schema` identifies the retained decision schema (`test:integration:decision-certified-citation-closure`), (`test:integration:decision-introduction-register`).

**Rule (Certified introduction refusals and supported family)** · `rule:cas:decision-introduction-refusals`

This introduction subset requires the source family's exact region to equal the admitted case domain, whose nonemptiness follows from partition checking (`rule:cas:decision-partition-admission`). Missing source equalities, unrelated replay targets, unsupported origins and mismatched coordinate boxes refuse (`test:integration:decision-introduction-rejects-incomplete-evidence`). Widened families or option conclusions refuse (`test:integration:decision-introduction-rejects-widening`); escaped slots, sibling frames and ordinary proofs cannot impersonate a certified frame (`test:integration:decision-certified-frame-refusals`). Changing the parent or selected option of a valid introduction refuses (`test:integration:decision-certified-frame-contract`). Membership cannot be recast as an elimination cover (`test:integration:decision-introduction-is-not-a-cover`).

**Rule (Portable certified frame schema)** · `rule:cas:decision-introduction-wire`

The current witness format carries certified contexts in record tag 37 and the closed decision certificate in certificate tag 14 with semantic version 1. The context references an earlier application record; import independently reconstructs that introduction before admitting the frame, then verifies the exact header and meet region. The certificate retains the whole partition contract, cut and original enclosure contracts; all source proofs remain ordered dependencies. Ordinary context records retain their existing encoding. Fresh-store export is byte-identical and citation closure retains the introduction (`test:integration:decision-certified-citation-closure`), (`rule:cas:decision-certified-frame`).

**Rule (Certified membership in local selection)** · `rule:cas:decision-certified-selection`

In a certified frame, `Task::Select` consumes an explicit checked membership premise for that exact frame and its full admitted region. `CaseSelect` cites the original introduction for unique partition ownership and checks local definedness of the actual selected value, retaining the certified slot and source hypotheses (`rule:cas:decision-certified-frame`), (`test:integration:decision-certified-selection-needs-membership`). A value defined nowhere on that region refuses as `RefutedDomain`; a nonuniform countercell that source assumptions may exclude remains pending (`test:integration:decision-certified-selection-local-definedness`), (`test:integration:decision-certified-selection-conditional-countercell`). Unsupported refinement remains pending and this membership supplies no elimination cover (`rule:cas:decision-introduction-refusals`).

**Example (Certified integer-surrogate lifecycle)** · `ex:cas:decision-introduction-integer-costs`

For the explicit 51/16 surrogate, introduction costs 2 Work and adds 2,820 graph bytes; its portable witness is 2,775 bytes. Frame admission costs 1,660 Work and 1,255 new graph bytes; interning the identical frame costs 1,646 Work with no new graph bytes. Membership costs 1 Work, adds 1,060 graph bytes and exports 2,927 bytes; fresh import costs 2,927 Work and retains 33,902 graph bytes. Staged thresholds for introduction, frame, interning, membership and import are respectively 79,328, 38,553, 38,553, 84,768 and 84,192 bytes (`test:integration:decision-introduction-lifecycle-integer`), (`test:integration:decision-introduction-resources-integer`). These figures remain specific to the surrogate; the original `10/Pi` lifecycle is measured separately (`ex:cas:decision-pi-membership-costs`).

**Example (Certified sign lifecycle)** · `ex:cas:decision-introduction-sign-costs`

For the original driven −75 target, introduction costs 2 Work and adds 2,640 graph bytes; its portable witness is 1,478 bytes. Frame admission costs 1,660 Work and 1,255 new graph bytes; identical interning costs 1,646 Work with no graph growth. Membership costs 1 Work, adds 1,060 graph bytes and exports 1,630 bytes; fresh import costs 1,630 Work and retains 18,368 graph bytes. The corresponding staged thresholds are 53,480, 23,025, 23,025, 47,040 and 53,032 bytes (`test:integration:decision-introduction-lifecycle-sign`), (`test:integration:decision-introduction-resources-sign`).

**Example (Certified phase lifecycle)** · `ex:cas:decision-introduction-phase-costs`

For the two nominal phase coordinates, introduction costs 3 Work and adds 4,141 graph bytes; its portable witness is 2,255 bytes. Frame admission costs 2,414 Work and 1,426 new graph bytes; identical interning costs 2,400 Work with no graph growth. Membership costs 1 Work, adds 1,111 graph bytes and exports 2,402 bytes; fresh import costs 2,402 Work and retains 28,454 graph bytes. The corresponding staged thresholds are 68,960, 37,782, 37,782, 71,744 and 71,168 bytes (`test:integration:decision-introduction-lifecycle-phase`), (`test:integration:decision-introduction-resources-phase`).

**Rule (Certified replay and cumulative accounting)** · `rule:cas:decision-introduction-cost-owners`

Portable import reconstructs the original source proofs, partition, cut and enclosure checks in the receiving store before admitting the frame; a source-store citation alone cannot authorize a fresh receiver (`rule:cas:decision-introduction-wire`). This explains why fresh import costs more Work than introduction in each fixture. The new certificate family owns no cache; identical context interning shares its graph record but still pays validation and lookup. Citation closure costs 625 Work and 600 staged/output bytes for integer and sign, or 906 Work and 864 staged/output bytes for phase. Literal resource twins cover Work, staging, retained graph payload and returned output, including 37 prior Work and 257 retained caller bytes (`test:integration:decision-introduction-resources-integer`), (`test:integration:decision-introduction-resources-sign`), (`test:integration:decision-introduction-resources-phase`).

**Example (Certified selection costs)** · `ex:cas:decision-certified-selection-costs`

Citing the retained partition reduces the integer-surrogate request to 370,442 generation and 599,405 checker Work, with a 3,186-byte witness; sign requires 112,596 and 268,573 Work with a 1,844-byte witness. The minimum successful generation allowances are 365,978 and 109,474 because optional response-envelope work can be omitted. Staged thresholds are 166,333 and 161,277 bytes; retained payload thresholds are 85,270 and 38,184 bytes. Phase selection remains `PendingPremise` at the exact-region boundary after 127,177 generation Work, requiring 83,275 staged and 80,694 retained bytes. Default limits are unchanged (`test:integration:decision-certified-selection-costs`), (`test:integration:decision-certified-selection-boundaries`), (`test:integration:decision-baseline-costs`).

**Theorem (Certified membership nonzero consequence)** · `thm:cas:decision-membership-nonzero`

Formal schema `decision.membership-nonzero`, version 1. Certified strict positive or negative membership makes the identical free coordinate defined and nonzero. Required premises: Exact certified membership slot and its checked local membership premise, strict selected guard and unchanged subject, retaining every source hypothesis. Standing: Lemma; instances are CAS-checked.

**Theorem (Original nonzero requirement discharge)** · `thm:cas:decision-nonzero-discharge`

Formal schema `decision.nonzero-discharge`, version 1. A checked certified sign consequence discharges one original nonzero requirement without changing the local equality or its retained requirements. Required premises: Original conditional defined-and-equal statement with exactly one pointwise nonzero residual and a checked decision.membership-nonzero fact on the identical context, region and predicate, retaining every source hypothesis. Standing: Lemma; instances are CAS-checked.

**Rule (Certified sign and original reciprocal)** · `rule:cas:decision-certified-sign`

`Certificate::DecisionNonZero(HypothesisRef)` under `RegionDecide` consumes one checked local membership premise from a certified ancestor slot zero and proves `NonZero` of the identical free Real coordinate under a strict positive or negative selected guard. `Certificate::DecisionDischarge` under `ContextClose` consumes the original conditional equality and this checked consequence, preserves its statement and requirements, clears exactly one matching pointwise residual and retains both the qualified membership and all source hypotheses (`thm:cas:decision-membership-nonzero`), (`thm:cas:decision-nonzero-discharge`). Certificate tags 15 and 16 carry semantic version 1 and are independently replayed. Zero, ordinary membership, sibling or escaped slots, widened regions and changed subjects refuse; altered original statements and unmatched guards cannot be discharged (`test:integration:decision-certified-sign-refusals`), (`test:integration:decision-certified-sign-zero-refusal`), (`test:integration:decision-certified-sign-ordinary-refusal`), (`test:integration:decision-certified-sign-discharge-refusals`), (`test:integration:decision-certified-sign-wire-versions`).

**Example (Original reciprocal acceptance twins)** · `ex:cas:decision-certified-reciprocal`

The driven negative target and its positive twin introduce their actual source equalities, certify the selected sign, prove `NonZero(x)` and discharge the original `1/x = 1/x` requirement on that local region. The final witnesses remain conditional on their original source equality and certified slot, and fresh replay retains those hypotheses (`test:integration:decision-certified-sign-negative-reciprocal`), (`test:integration:decision-certified-sign-positive-reciprocal`). Membership alone still leaves the reciprocal guard open until the consequence is explicitly used (`test:integration:decision-certified-sign-needs-consequence`).

**Example (Certified sign consequence costs)** · `ex:cas:decision-certified-sign-costs`

From an admitted negative frame, the checked membership-to-nonzero proof costs 2 Work with a 50,224-byte staged threshold and 25,265-byte retained payload threshold; the complete original-reciprocal discharge costs 4 Work with thresholds 54,960 and 27,772. The positive twin costs 2 Work with thresholds 51,504 and 26,885, then 4 Work with thresholds 56,240 and 29,392. Fresh complete-witness import costs 1,914 Work, 54,384 staged bytes and 22,980 retained bytes for negative, or 1,957 Work, 55,664 staged bytes and 23,482 retained bytes for positive. In-store proof checking needs no `OutputBytes` allowance; import needs 800 for the replayed enclosure contract. These are allowance thresholds, distinct from portable witness lengths and allocator measurements (`test:integration:decision-certified-sign-boundaries`), (`rule:cas:decision-introduction-cost-owners`), (`ex:cas:decision-certified-reciprocal`).

**Rule (Declared native Integer results)** · `rule:cas:integer-case-results`

`CasesDraft::sort` declares the exact result sort before admission; every arm must match, including the first, and mixed Real/Integer arms refuse with `SymbolSortMismatch` atomically (`test:integration:integer-case-declared-results`). `AtomicSort::Integer` is an existing atomic value sort with exact integral rational literals, free declarations and explicit bound slots; it has no registered scalar ambient or placement edge (`test:integration:integer-case-literal-contract`), (`test:integration:integer-case-bound-result`). Scalar spaces remain Real and Complex as described in `docs/design/cas-symbol-sorts.md`. Finite integer cuts and partitions consume Integer options directly, and certified selection retains the exact Integer 3 for the 51/16 surrogate (`test:integration:decision-cut-integer-result`), (`test:integration:decision-certified-selection-costs`).

**Rule (Integer selection replay contract)** · `rule:cas:integer-selection-replay`

The selected Integer result replays in a fresh store against an independently reconstructed context, case, region and expected Integer 3, then re-exports byte-identically. Replacing only the expected result by Real 3 refuses without graph growth (`test:integration:decision-integer-selection-replay`), preserving exact result identity through the certified selection contract (`rule:cas:decision-certified-selection`).

**Example (Native Integer admission costs)** · `ex:cas:integer-case-admission-costs`

A literal Integer 3 association and its declared Integer case admit together at 1,534 Work, with 4,368 staged bytes, 3,311 total retained graph bytes and 965 added graph bytes in the fixture. Exact N/N−1 tests include 37 prior Work and atomic batch rollback (`test:integration:integer-case-admission-boundaries`). Fixed result enums fit the existing fixed draft reservation; named payloads remain bounded before copying (`test:integration:integer-case-result-name-budget`). Ordinary baseline, sign, phase and closed-replay costs remain unchanged (`test:integration:decision-baseline-costs`), (`test:integration:decision-introduction-lifecycle-sign`), (`test:integration:decision-introduction-lifecycle-phase`), (`rule:cas:decision-enclosure-replay`).

**Rule (Typed option proof ownership)** · `rule:cas:integer-case-proof-costs`

Integer option literals retain distinct graph identities from the Real literals used as region endpoints. The five-cell fixture therefore adds typed option records to its proof closure; its current introduction, membership, import and selection costs follow those exact dependencies (`ex:cas:decision-introduction-integer-costs`), (`ex:cas:decision-certified-selection-costs`). Case syntax and draft measurement introduce no new cache, primitive, scalar-space registration, wire record or default limit (`rule:cas:integer-case-results`), (`rule:cas:integer-selection-replay`).

**Example (Explicit floor frame boundary)** · `ex:cas:integer-case-family-boundary`

The explicit declarations q:Real and n:Integer express `n <= q < n+1` using `IntegerEmbed` in the comparisons, with Integer n as the case result. Declaring the nonnegative range costs 15,315 Work; its native association/case admission costs 6,925 Work and adds 965 graph bytes. The bounded `[0,5)` twin costs 17,527 and 7,561 Work and adds the same graph bytes. Complete partition checking refuses `UnsupportedCertificate` after 364 or 1,164 Work, with no graph growth; ordinary selection remains `PendingPremise` at the exact-region partition after 647,440 or 703,003 Work (`test:integration:integer-case-family-boundary`). Syntax admission supplies no projected cover or uniqueness lemma for either family, as required by `docs/design/decision-nodes.md` (`rule:cas:decision-partition-authority`).

**Theorem (Unique Integer floor family)** · `thm:cas:decision-integer-floor-family`

Formal schema `decision.integer-floor-family`, version 2. Every admitted Real coordinate has exactly one Integer index in the declared floor relation and range. Required premises: Exact finite native case on the explicit mixed frame, Integer result identical to its bound index, complete half-open floor relation, nonempty exact range intersected with the declared count domain, identical projected input domain and exact endpoint binding proofs retaining every used hypothesis. Standing: Lemma; instances are CAS-checked.

**Assumption (Unique Integer family)** · `assum:cas:hyp-integer-family`

Formal hypothesis `hyp.integer-family`, version 2. Every admitted projected input has exactly one Integer index in the stated native relation and range. Required premises: Exact case, Real coordinate, explicit Integer binder, projected domain, optional Integer endpoints and count-domain intersection; a retained statement is not a checked floor-family lemma. Standing: Hypothesis; every undischarged use remains conditional.

**Rule (Explicit floor projection)** · `rule:cas:decision-integer-family`

`Statement::IntegerFamily` names its finite native case, Real coordinate, bound Integer coordinate, projected domain and optional Integer endpoints. `Primitive::RegionDecide` with `Certificate::None` checks the complete affine conjunction `n <= q < n+1`, the exact index range, and the identical projected range in q; a literal nonempty interval or exact missing-bound constructor establishes cover and uniqueness for every admitted q (`thm:cas:decision-integer-floor-family`). Original operands are checked before affine cancellation, and the typed witness carries the registered lemma through ordinary export, import and citation closure (`test:integration:integer-family-cover`). Integer-affine endpoints require exact whole-domain binding proofs, and the declared count domain is intersected explicitly (`rule:cas:decision-parameter-family`); certified selection consumes this projected theorem (`rule:cas:integer-family-selection`); the formal hypothesis kind names the proposition shape and confers no checker authority by itself (`assum:cas:hyp-integer-family`).

**Example (Nonnegative floor-family ownership)** · `ex:cas:integer-family-nonnegative-costs`

The nonnegative family proof costs 1 Work and 79,744 staged bytes, adds 1,087 graph bytes, and retains a 1,010-byte canonical witness. Fresh-store inspection costs 1,010 Work and 79,040 staged bytes, with 11,939 total graph payload bytes; proof admission has the same total payload limit. Both operations succeed with zero output allowance, and literal `N`/`N−1` tests cover each owning limit and cumulative Work (`test:integration:integer-family-resource-boundaries`). Inspection reconstructs the syntax and independently reruns the theorem checker before publishing its citation (`test:integration:integer-family-cover`); the family checker adds no cache.

**Example (Bounded floor-family ownership)** · `ex:cas:integer-family-bounded-costs`

The `[0,5)` family proof costs 1 Work and 87,616 staged bytes, adds 1,146 graph bytes, and retains a 1,256-byte canonical witness. Fresh-store inspection costs 1,256 Work and 86,912 staged bytes; both require 14,897 total graph payload bytes and accept zero output allowance (`test:integration:integer-family-resource-boundaries`). An independently built expected judgment accepts the exact witness and atomically refuses a changed range (`test:integration:integer-family-cover-expected`); widened domains, empty ranges and closed upper edges likewise refuse (`test:integration:integer-family-cover-domain-hole`), (`test:integration:integer-family-cover-refusals`), (`test:integration:integer-family-cover-closed-upper`).

**Rule (Bound Integer parameters)** · `rule:cas:decision-parameter-family`

Each nonliteral Integer-affine endpoint consumes one ordered checked equality to an exact Integer literal on the full source domain. The family lemma retains every used hypothesis and checks all lower/upper pairs after intersection with its optional declared count domain, refusing empty intersections. Both native relation and projected q-domain must contain the identical symbolic endpoint and count constraints; missing bounds are exact constructors (`thm:cas:decision-integer-floor-family`). The unchanged unbound contract still refuses before endpoint discharge (`test:integration:integer-family-parameter-unbound`), while admitted bindings replay with their source conditions (`test:integration:integer-family-parameter-cover`).

**Example (Parameter floor-family ownership)** · `ex:cas:integer-family-parameter-costs`

The `(a,b)=(2,5)` family intersected with `n >= 0` costs 3 Work and 110,680 staged bytes, adds 3,479 graph bytes, and retains a 1,896-byte canonical witness. Fresh-store inspection costs 1,896 Work and 109,976 staged bytes; both require 22,810 total graph payload bytes and accept zero output allowance. With `a=-2`, proof and replay cost 3 and 1,896 Work; both binding hypotheses remain explicit (`test:integration:integer-family-parameter-cover`). Literal N/N−1 and prior-usage checks pin the positive fixture's resources and atomic refusal (`test:integration:integer-family-parameter-resource-boundaries`); original nonlinear endpoints still refuse despite exact binding assumptions (`test:integration:integer-family-parameter-nonlinear`).

**Theorem (Certified Integer projection)** · `thm:cas:decision-integer-family-selection`

Formal schema `decision.integer-family-selection`, version 1. The unique projected result of the declared floor family is the selected exact Integer. Required premises: Checked identical floor-family theorem, whole-domain coordinate-to-target equality, exact original-target enclosure wholly inside the selected half-open cell and checked index-range membership, retaining every used hypothesis. Standing: Lemma; instances are CAS-checked.

**Assumption (Selected Integer projection)** · `assum:cas:hyp-integer-selection`

Formal hypothesis `hyp.integer-selection`, version 1. The declared family's unique projected Integer equals the exact selected value. Required premises: Complete Integer family and selected Integer literal; a retained statement alone confers no certified selection or materialization authority. Standing: Hypothesis; every undischarged use remains conditional.

**Rule (Certified family selection and capacity)** · `rule:cas:integer-family-selection`

`Statement::IntegerSelection` names the original family and selected Integer literal. `Primitive::CaseSelect` consumes its checked family theorem and whole-domain coordinate equality, while `Certificate::IntegerSelection` retains the original enclosure, including any finite π certificate (`thm:cas:decision-integer-family-selection`), (`rule:cas:decision-pi-dependencies`). The checker independently replays the target, requires the entire enclosure to lie in the selected half-open cell and checks the same range constraints. The original `10/Pi` selects exact Integer three with the family and π lemmas retained through fresh replay (`test:integration:integer-family-pi-selection`). Missing evidence, a boundary-crossing box, a too-wide constant bound and a changed selected Integer refuse atomically (`test:integration:integer-family-pi-refusals`). Exact parameter selections and independent expected-judgment replay preserve their earlier contracts (`test:integration:integer-family-selection-parameters`), (`test:integration:integer-family-selection-expected`).

**Rule (Separate executable count conversion)** · `rule:cas:integer-selection-capacity`

`Cas::materialize_integer_selection` consumes a sealed checked selection witness and an inclusive `u64` capacity. It returns the exact nonnegative count only when the value fits both the machine type and the declared capacity; otherwise `DecisionMaterializationCapacity` leaves the mathematical witness unchanged. The caller retains the witness and its original qualified assumptions with the materialized count (`thm:cas:decision-integer-family-selection`), (`test:integration:integer-family-selection-capacity`). A selected Integer remains a mathematical result until a downstream descriptor maps it to a physical counted kind; no heap count representation is introduced.

**Example (Materialization boundaries)** · `ex:cas:integer-selection-capacity-boundaries`

The checked N=3 witness materializes at inclusive capacity 3 using 37 Work; capacity 2 returns `DecisionMaterializationCapacity`. Exact N/N−1 and prior-usage checks retain spent Work and leave graph state and canonical witness bytes unchanged (`test:integration:integer-family-materialization-work`), (`test:integration:integer-family-selection`). A mathematical negative selection refuses count conversion, zero succeeds at capacity zero, `u64::MAX` succeeds at that capacity and the next Integer remains an exact selection with a typed capacity refusal (`test:integration:integer-family-selection-nonnegative-capacity`), (`test:integration:integer-family-selection-capacity`).

**Example (Nonnegative projected selection costs)** · `ex:cas:integer-selection-nonnegative-costs`

Selecting N=3 from the nonnegative family at rational target 51/16 with enclosure `[203/64,205/64]` costs 3 Work and 79,744 staged bytes, adds 3,767 graph bytes, and retains a 1,416-byte witness. The source graph requires 16,693 payload bytes; fresh-store inspection costs 1,416 Work, 79,040 staged bytes and 16,181 payload bytes. Both accept zero output allowance and retain the coordinate equality assumption (`test:integration:integer-family-selection`), (`test:integration:integer-family-selection-resource-boundaries`). This rational fixture remains distinct from the original LC acceptance and its checked π certificate (`ex:cas:integer-selection-pi-costs`).

**Example (Bounded projected selection costs)** · `ex:cas:integer-selection-bounded-costs`

The same selected Integer and enclosure under the `[0,5)` family cost 3 Work and 87,616 staged bytes, add 3,885 graph bytes, and retain a 1,666-byte witness. The source graph requires 19,710 payload bytes; fresh-store inspection costs 1,666 Work, 86,912 staged bytes and 19,198 payload bytes. Literal N/N−1 and prior-usage checks cover both proof and replay, including zero output allowance and atomic graph rollback (`test:integration:integer-family-selection`), (`test:integration:integer-family-selection-resource-boundaries`).

**Theorem (Machin bounds for pi)** · `thm:cas:constant-pi-machin-bounds`

Formal schema `constant.pi-machin-bounds`, version 1. The claimed closed rational interval contains mathematical pi. Required premises: Exact finite alternating sums for atan(1/5) and atan(1/239), their signed next-term remainders, Machin's identity and outward rational endpoint comparisons. Standing: Lemma; instances are CAS-checked.

**Rule (Checked finite pi certificates)** · `rule:cas:pi-machin-certificates`

`PiBoundCertificate::check` reconstructs each stated partial sum in exact rational arithmetic, places the omitted arctangent remainder between zero and the next signed term, combines the two intervals with coefficients 16 and −4, and checks outward containment in the claimed interval (`thm:cas:constant-pi-machin-bounds`). The sealed `CheckedPiBounds` retains the expansion, endpoints, revision and formal schema. False sums, insufficient terms, inward or reversed endpoints and unknown versions refuse; scalar results and external provenance have no authority. The fixed analytic derivation is the root statement “Machin identity and signed remainders” in the CAS design.

**Rule (Measured Machin certificate resources)** · `rule:cas:pi-machin-resources`

The LC certificate uses term counts `[2,1]` and costs 18,179 Work, 539 arithmetic steps and 680 returned bytes; the adjacent dyadic endpoints over denominator 2^96 use `[21,7]` and cost 355,924 Work, 4,669 steps and 1,104 returned bytes (`test:integration:pi-machin-costs`). Exact Work, arithmetic-step and returned-byte boundaries include N and N−1, prior caller Work and unchanged input certificates on refusal (`test:integration:pi-machin-resources`). Arithmetic and conservative retained scratch are charged to the caller's cumulative ledger; failure restores temporary limits while spent Work remains spent. No default changes and requests that do not invoke this theorem pay no new cost (`rule:cas:pi-machin-certificates`).

**Rule (Retained pi theorem dependencies)** · `rule:cas:decision-pi-dependencies`

The portable enclosure origin retains its original target, complete finite Machin expansion, exact sums, claimed π interval and semantic revision (`rule:cas:pi-machin-certificates`). Origin tag four adds this payload without changing earlier origin encodings. `ProofCitation::constant_schema` exposes the consumed constant theorem within the ordinary checked application closure; fresh-store replay reconstructs the original domains, finite expansion and rational interval operations before restoring membership (`test:integration:decision-pi-certified-membership`). Changes to the portable theorem revision, term counts, exact sums and interval endpoints refuse atomically (`test:integration:decision-pi-wire-refusals`). No scalar certificate attachment, external success flag or cached numerical value substitutes for those reductions.

**Example (Original LC certified membership costs)** · `ex:cas:decision-pi-membership-costs`

The original `10/Pi` enclosure introduces qualified membership in `[3,4)` for 2 Work. Its portable membership witness is 3,073 bytes and fresh membership replay costs 3,073 Work (`test:integration:decision-pi-membership-costs`). The receiver reconstructs the source equality, Machin certificate, original expression, partition, cut and certified frame inside the prepaid replay (`rule:cas:decision-pi-dependencies`). Literal N/N−1 and prior-Work checks preserve graph occupancy and retained state on refusal (`test:integration:decision-pi-membership-resources`). The source equality remains a qualified assumption; the original 51/16 fixture and all rational-only pins retain their proof costs (`ex:cas:decision-introduction-integer-costs`).

**Example (Original LC projected Integer selection)** · `ex:cas:integer-selection-pi-costs`

The worked LC acceptance uses the original `10/Pi` target with enclosure `[203/64,205/64]`, selecting exact Integer N=3 through the nonnegative or bounded floor family (`test:integration:integer-family-pi-selection`). The nonnegative proof costs 3 Work, imports for 1,562 Work and exports 1,562 bytes; the bounded proof costs 3 Work, imports for 1,812 Work and exports 1,812 bytes (`test:integration:integer-family-pi-costs`). Literal N/N−1 and prior-Work checks preserve atomic graph publication and retained state (`test:integration:integer-family-pi-resources`). Capacity three returns three and capacity two refuses; source correspondence remains a qualified assumption and both the family and π lemmas remain in the citation closure (`rule:cas:integer-selection-capacity`). The 51/16 surrogate keeps its own tests and unchanged resource pins (`ex:cas:integer-selection-nonnegative-costs`), (`ex:cas:integer-selection-bounded-costs`).

**Rule (Borrowed certified selection evidence)** · `rule:cas:integer-selection-evidence`

`Cas::integer_selection_evidence` authenticates a sealed certified selection root and borrows its retained `IntegerSelection` and original `RationalEnclosure`, including the exact target, source context, input family, endpoints and origin. It rechecks neither the proof nor executable capacity; the witness retains all qualified assumptions and no physical interpretation is inferred (`thm:cas:decision-integer-family-selection`), (`rule:cas:integer-selection-capacity`). The view costs 4 Work with literal 4/3 and prior-Work boundaries, creates no graph records and refuses foreign, nonselection and residual-bearing roots (`test:integration:integer-selection-evidence-view`), (`test:integration:integer-selection-evidence-work`), (`test:integration:integer-selection-evidence-roots`), (`test:integration:integer-selection-evidence-residual`).

**Example (Scalar baseline for lattice coordinates)** · `ex:cas:lattice-scalar-baseline`

The unrestricted scalar floor-family proof costs 1 Work, adds 1,028 graph bytes and exports an 868-byte witness; fresh-store inspection costs 868 Work and retains 10,039 graph bytes (`test:integration:lattice-scalar-baseline`). Literal `N`/`N−1` Work boundaries cover proof and replay, including 37 prior Work and atomic graph rollback (`test:integration:lattice-scalar-baseline-work`). The nonnegative and bounded families keep their existing 1/1 proof Work, 1,010/1,256 replay Work and 1,010/1,256 witness-byte pins (`ex:cas:integer-family-nonnegative-costs`), (`ex:cas:integer-family-bounded-costs`). These are one-coordinate measurements of the registered scalar theorem, not a multidimensional cover cost (`thm:cas:decision-integer-floor-family`).

**Rule (Existing exact representation for lattice admission)** · `rule:cas:lattice-existing-representation`

`AtomicSort::Matrix` declares an exact entry field and literal or parameter extents; `Operator::Matrix` retains explicit row-major scalar operands, while a vector can use a one-column matrix. `ExactAffineMap` already retains the homogeneous matrix `[B,φ;0,1]`, and its inverse producer checks exact determinant and matrix identities with original domains and qualified parameter hypotheses (`test:integration:general-map-inverse-identity`), (`test:integration:map-inverse-family-refusals`), (`test:integration:map-inverse-checks-original-zero-operands`). The lattice admission owner can reuse this vocabulary and the scalar floor theorem of (`thm:cas:decision-integer-floor-family`); neither existing matrix syntax nor these scalar measurements supply a lattice admission or affine product-cover theorem. The root requirement “CAS affine admission and product cover” remains the implementation boundary.

**Rule (Checked affine lattice basis admission)** · `rule:cas:lattice-basis-admission`

`Cas::admit_lattice_basis` accepts a `LatticeBasisQuestion` retaining the original explicit square Real basis, a matching one-column offset and their identical declaration/context. Its nonempty ordered rows declare the positional coordinate frame. Admission checks every original entry domain before cancellation, reuses the exact affine determinant/inverse producer, and independently checks both homogeneous multiplication orders; `CheckedLatticeBasis` retains the exact map `t = A·(q − φ)`, determinant certificate and two ordinary equality witnesses (`test:integration:lattice-basis-rank`), (`test:integration:lattice-basis-phase`). Parameter hypotheses remain qualified in all used witnesses (`test:integration:lattice-basis-parameters`). This implements the basis prerequisite of the root rule “Checked basis admission”; it supplies no index range, cell cover or tuple selection.

**Rule (Lattice basis refusal and unresolved outcomes)** · `rule:cas:lattice-basis-outcomes`

An identically singular basis returns `ReadingSingular`, unsupported rectangles return `ReadingShape`, and an undefined original entry returns `RefutedDomain`, including an undefined offset beside a singular coefficient (`test:integration:lattice-basis-rank`), (`test:integration:lattice-basis-shapes`), (`test:integration:lattice-basis-original-domains`). Missing supported definedness or nonsingularity evidence returns `LatticeBasisOutcome::Unresolved` with no partial admission; this includes an unguarded parameter and the finite constant `Pi − 3` when the supported checker cannot prove its sign (`test:integration:lattice-basis-parameters`), (`test:integration:lattice-basis-unresolved-constant`). Unsupported scalar grammars retain their ordinary typed faults; no numerical determinant or estimate supplies proof (`rule:cas:lattice-basis-admission`).

**Rule (Retained basis evidence and replay)** · `rule:cas:lattice-basis-evidence`

`Cas::validate_lattice_basis` authenticates the local admission against its original matrix, offset and context handles. A unimodular shear or Integer lattice offset shift preserves the point set but refuses that identity check, as do foreign stores and changed contexts (`test:integration:lattice-basis-identities`). Ordinary witness export and expected-judgment replay reconstruct the determinant and both inverse identities in a fresh store; independently true identities for changed bases, offsets or contexts refuse reuse, and parameter replay retains its original hypothesis scope (`test:integration:lattice-basis-replay`), (`test:integration:lattice-basis-parameters`). These are basis witnesses under (`rule:cas:lattice-basis-admission`); range admission and its portable affine cover are specified by (`rule:cas:lattice-index-domains`), (`rule:cas:lattice-cover`); original-target selection and exact mathematical outputs are implemented under (`rule:cas:lattice-tuple-selection`), (`rule:cas:lattice-exact-outputs`).

**Example (Lattice admission resource owners)** · `ex:cas:lattice-basis-costs`

The determinant-one two-dimensional fixture costs 94,807 Work, adds 20,963 graph bytes and retains witnesses of 721/997/997 bytes for nonsingularity/right inverse/left inverse. The negative-determinant skew twin costs 98,788 Work with 821/1,147/1,147-byte witnesses; the exact `2π` phase fixture costs 49,394 Work with 688/971/971-byte witnesses (`test:integration:lattice-basis-costs`). Literal `N`/`N−1` checks pin all three admission Work costs, including 37 prior Work and atomic rollback (`test:integration:lattice-basis-work`). The local original-question validation costs 7 Work with its own 7/6 and prior-usage checks (`test:integration:lattice-basis-validation-work`). Existing scalar and reading-map paths pay no new checks, with unchanged default limits (`ex:cas:lattice-scalar-baseline`), (`rule:cas:lattice-basis-admission`).

**Rule (Lattice dimension and proof capacity)** · `rule:cas:lattice-basis-capacity`

Admission uses the existing `MatrixEntries`, `ComponentBits`, `WitnessBytes`, `OutputBytes`, staged-payload and retained-payload ceilings under one monotone ledger. For the determinant-one fixture their measured boundaries are respectively 9 homogeneous matrix entries, 3 component bits, 2,715 aggregate witness bytes, 3,227 returned bytes, 83,379 staged bytes and 26,032 total graph bytes; each has literal `N`/`N−1` tests, and 257 retained caller bytes add to the staged requirement (`test:integration:lattice-basis-capacities`). The dimension is positive and square, and all failure paths roll back the enclosing transaction without refunding Work (`test:integration:lattice-basis-shapes`), (`test:integration:lattice-basis-work`). The reused producer builds determinant/cofactor proposals by finite permutations and independently checks them; this subset makes no cubic-time producer claim for arbitrary dimension (`rule:cas:lattice-basis-admission`).

**Example (Measured basis proof phases)** · `ex:cas:lattice-basis-phase-costs`

A temporary failing phase diagnostic of (`ex:cas:lattice-basis-costs`) measured 18 Work for the determinant-one original-domain precheck, 65,369 for its nonsingularity proof, and 159,643/159,707 for the two inverse-identity checks. Thus the right-inverse check costs about 2.4 times the nonsingularity proof, and the two identity checks use about 67% of total admission Work. For the phase basis the corresponding costs are 13, 54,364 and 89,613/89,363 Work. The diagnostic was removed after measurement; the permanent pins cover the complete operation (`test:integration:lattice-basis-costs`), (`test:integration:lattice-basis-work`).

**Requirement (Separate proof-cost optimizations)** · `req:cas:lattice-basis-proof-sharing`

The baseline retains both directly replayable affine identities of (`rule:cas:lattice-basis-evidence`). Deriving the second multiplication order from a square inverse would require a separately registered executable lemma with complete scope/replay checks. A temporary scalar diagnostic for `2π` measured 30,064 Work for the nonzero quotient and 34,430/34,428 for the two scalar products, totaling 98,922; these exclude construction and the translated-affine correspondence, so they are not a replacement admission cost (`ex:cas:lattice-basis-phase-costs`). A scalar specialization and shared inverse lemma remain optimizations to verify separately; the existing default admits all current fixtures without either change (`ex:cas:lattice-basis-costs`), (`rule:cas:lattice-basis-capacity`).

**Rule (Checked Cartesian lattice index domains)** · `rule:cas:lattice-index-domains`

`Cas::admit_lattice_index_domain` retains an ordered product of existing checked Integer floor families, admitting `ℤ^d`, signed Integer boxes and exact endpoint/count intersections (`test:integration:lattice-index-domains`). Each distinct Real coordinate and Integer index belongs to the original basis frame. The common parameter domain is ambient, scalar projected contexts are direct restrictions with no new hypotheses, and original basis entries, offsets, assumptions and endpoints are independent of all bound coordinates and indices (`test:integration:lattice-index-scope`). This deliberately restricted constructor implements the range prerequisite of the root definition “Declared Integer index domain”; arbitrary coupled parameter domains remain unsupported.

**Rule (Exact projected range identity and replay)** · `rule:cas:lattice-index-identity`

The admitted coordinate domain is exactly the native intersection of the scalar projected domains; `D_K` denotes its inverse image under the retained affine inverse. Widening that intersection, omitting a factor or proof, changing an endpoint or repeating a binder refuses (`test:integration:lattice-index-refusals`). Every scalar endpoint-binding premise remains in its stored proof closure with hypotheses from the original common parameter frame or its ancestors; missing bindings and additional local assumptions refuse (`test:integration:lattice-index-scope`). Fresh scalar replay followed by range admission preserves those identities and rejects changed parameter contexts (`test:integration:lattice-index-replay`). This is range admission under (`rule:cas:lattice-index-domains`); the separate portable affine product-cover judgment is implemented under (`rule:cas:lattice-cover`).

**Example (Measured lattice range resource boundaries)** · `ex:cas:lattice-index-costs`

Range admission costs 1,364 Work for `ℤ^2`, 1,389 for the signed box and 875 for the one-coordinate parameter/count intersection, after basis and scalar proofs already exist. Literal `N`/`N−1` checks include 37 prior Work and unchanged graph snapshots (`test:integration:lattice-index-work`). The parameter fixture needs 769 output bytes, 3,633 staged bytes and 10 condition atoms; 257 retained caller bytes raise the staged boundary to 3,890, each with a literal refusal twin (`test:integration:lattice-index-capacities`). The read-only wrapper publishes no graph nodes, retains spent Work, and changes no default or existing path cost (`rule:cas:lattice-index-domains`).

**Theorem (Finite affine lattice floor cover)** · `thm:cas:decision-lattice-floor-cover`

Formal schema `decision.lattice-floor-cover`, version 1. Every point in the exact affine projected domain has exactly one ordered Integer tuple in the declared half-open product range. Required premises: Original homogeneous basis and offset, checked nonzero determinant and both inverse identities, followed by one checked scalar floor family per distinct coordinate under the common independent parameter frame, with exact projected domains and all binding hypotheses retained. Standing: Lemma; instances are CAS-checked.

**Assumption (Affine lattice cover)** · `assum:cas:hyp-lattice-cover`

Formal hypothesis `hyp.lattice-cover`, version 1. Every point of the exact affine projected domain belongs to one half-open lattice cell indexed by the declared product range. Required premises: Original basis, offset, common parameter context, ordered scalar ranges and affine inverse; a retained statement is not a checked product-cover lemma. Standing: Hypothesis; every undischarged use remains conditional.

**Rule (Checked finite affine product cover)** · `rule:cas:lattice-cover`

`Cas::prove_lattice_cover` publishes `Statement::LatticeCover` using the closed schema (`thm:cas:decision-lattice-floor-cover`). Its ordered direct premises are the determinant certificate, both homogeneous inverse identities and one existing scalar floor-family theorem per coordinate. The checker matches every original basis and offset entry to the forward map, both ordered products to exact identities, and every scalar range to its original parameter scope (`test:integration:lattice-cover-domains`), (`rule:cas:lattice-index-domains`). Existence and uniqueness compose coordinate-wise through the exact affine bijection: only points with `A·(q − φ)` in the retained projected intersection are covered. The finite schema has `d + 3` direct premises and never enumerates K or creates an arm per cell; it supplies neither a target enclosure nor tuple selection.

**Rule (Affine cover identity and ordinary replay)** · `rule:cas:lattice-cover-replay`

The ordinary portable witness retains the original context, basis, offset, ordered scalar ranges, exact projected domain, forward map, inverse and determinant. Fresh inspection checks all prerequisite proofs and preserves their qualified hypotheses; expected-judgment replay refuses changed basis, Integer offset shift, binder order or parameter context (`test:integration:lattice-cover-replay`), (`test:integration:lattice-cover-domains`). Direct public-schema checks refuse changed affine handles, swapped inverse proofs, missing or duplicated premises, widened projected domains, repeated binders and coordinate-dependent bases (`test:integration:lattice-cover-forgeries`), (`test:integration:lattice-cover-missing-premises`), (`test:integration:lattice-cover-coupled-basis`). These checks implement the finite cover of (`rule:cas:lattice-cover`) under the ambient independent parameter-frame restriction of (`rule:cas:lattice-index-domains`); arbitrary coupled range contexts remain unsupported.

**Example (Composition and replay costs for lattice ranges)** · `ex:cas:lattice-cover-range-costs`

With basis and scalar prerequisites already retained, the identity-basis `ℤ^2` cover costs 123,748 Work with a 2,332-byte witness; fresh inspection costs 2,332 Work. The signed-box cover costs 195,204 Work with 3,664 bytes and 3,664 replay Work. The one-coordinate parameter/count intersection costs 154,260 Work with 3,005 bytes and 3,005 replay Work (`test:integration:lattice-cover-costs`). Replay rechecks the determinant, both inverse identities and scalar floor lemmas inside the prepaid phase, so the fresh entry costs equal witness bytes (`rule:cas:lattice-cover-replay`).

**Example (Composition and replay costs for affine fixtures)** · `ex:cas:lattice-cover-affine-costs`

The translated determinant-one two-dimensional cover costs 150,187 Work with a 2,910-byte witness and 2,910 fresh replay Work; the translated negative-determinant skew cover costs 157,513 Work with 3,110 bytes and 3,110 replay Work. The exact `2π` phase cover with offset `π` and the parameter/count range costs 183,074 Work with 3,577 bytes and 3,577 replay Work (`test:integration:lattice-cover-costs`). These are finite composition costs after the separately measured basis and range prerequisites; the six fixtures use unchanged defaults, and their measured range does not establish asymptotic dimension scaling (`ex:cas:lattice-basis-costs`), (`ex:cas:lattice-index-costs`), (`rule:cas:lattice-cover`).

**Rule (Affine cover resource refusal)** · `rule:cas:lattice-cover-capacity`

Each of the six composition and fresh-replay Work figures has literal `N`/`N−1` tests; the parameter fixture also retains 37 prior Work on the same monotone ledger (`test:integration:lattice-cover-work`). Its witness and simultaneous staged-payload boundaries are 3,005 and 91,770 bytes, with literal refusal twins; 257 retained caller bytes raise the staged boundary to 92,027 (`test:integration:lattice-cover-capacities`). Every refusal restores the original graph counts and canonical snapshot without refunding Work. The cover uses ordinary witness and storage ceilings, and no default or existing scalar, basis or range pin changes (`ex:cas:lattice-cover-range-costs`), (`rule:cas:lattice-basis-capacity`).

**Example (Measured scalar baseline for lattice selection)** · `ex:cas:lattice-selection-scalar-baseline`

The original `10/Pi` enclosure costs 57,923 Work; nonnegative selection proof/fresh inspection costs 3/1,562 Work with 1,562 witness bytes, and bounded selection costs 3/1,812 Work with 1,812 bytes. Literal `N`/`N−1` tests pin the current proof and replay costs (`test:integration:integer-family-pi-costs`), (`test:integration:integer-family-pi-resources`), (`test:integration:decision-pi-resources`). These costs exclude source construction and keep the existing scalar owners separate from the later vector wrapper and affine cover of (`ex:cas:lattice-cover-range-costs`).

**Rule (Scalar enclosure reuse boundary for vector selection)** · `rule:cas:lattice-selection-enclosure-baseline`

The reusable coordinate grammar is `RationalEnclosure`, retaining the exact original target, context, actual input region, rational endpoints and checked replay origin (`def:cas:decision-enclosure-contract`). Closed rational normalization and Machin interval replay already check original operands and reciprocal domains (`rule:cas:decision-enclosure-replay`). A `CheckedRationalEnclosure` is local evidence without portable proof authority; the scalar selection certificate retains the complete enclosure in its ordinary witness (`rule:cas:decision-enclosure-authority`), (`rule:cas:integer-family-selection`). Ordered vector identity is implemented under (`rule:cas:lattice-original-box`); inverse-map box replay is implemented under (`rule:cas:lattice-affine-box`), (`rule:cas:lattice-coordinate-box`), and the complete portable tuple theorem is implemented under (`rule:cas:lattice-tuple-selection`).

**Rule (Original vector box contract)** · `rule:cas:lattice-original-box`

`RationalBoxEnclosure` names one nonempty explicit Real column, its exact context and actual input family, and an ordered `RationalEnclosure` for each original operand. `Cas::check_rational_box_enclosure` checks those identities and reuses scalar original-expression validation for every coordinate, returning a sealed `CheckedRationalBoxEnclosure` only after all coordinates pass (`test:integration:lattice-original-boxes`), (`def:cas:decision-enclosure-contract`), (`rule:cas:decision-enclosure-replay`). The receipt retains every exact origin and Machin certificate but creates no portable witness, local membership or tuple selection, preserving (`rule:cas:decision-enclosure-authority`).

**Rule (Vector box identity and atomic refusal)** · `rule:cas:lattice-original-box-refusal`

Changing the original vector, coordinate order, arity, scalar context or scalar input family refuses at the vector checker; a false final coordinate or unsupported origin refuses at the reused scalar checker (`test:integration:lattice-original-box-identities`), (`test:integration:lattice-original-box-refusals`). Rational-only fixtures preserve graph counts and canonical snapshots; a successful first Machin citation admits the node of (`rule:cas:pi-graph-publication`). Every refusal preserves the original graph and exposes no partial vector, including exhausted cumulative Work and insufficient returned ownership (`test:integration:lattice-original-box-work`), (`test:integration:lattice-original-box-output`). These checks establish the original-box portion of (`rule:cas:lattice-original-box`); the separate affine transport and portable selection operations are implemented under (`rule:cas:lattice-affine-box`), (`rule:cas:lattice-tuple-selection`).

**Example (Original vector box replay costs)** · `ex:cas:lattice-original-box-costs`

The wide torus box `[18,21] × [9,10]` costs 16,280 Work and its narrow twin `[19,20] × [9,10]` costs 16,344; each retains 1,840 logical bytes. The phase-wrap box `[15/2,8]`, wrap-straddling box `[6,13/2]` and scalar LC box `[203/64,205/64]` cost 57,039, 56,015 and 58,186 Work respectively, each retaining 1,592 bytes (`test:integration:lattice-original-box-costs`). Constant replay dominates these fixtures despite their smaller dimension. Each Work cost has a literal `N`/`N−1` check including 37 prior Work, and both returned sizes have literal output boundaries (`test:integration:lattice-original-box-work`), (`test:integration:lattice-original-box-output`). These are local original-box checks, without affine transport, proof construction or fresh witness replay; the existing scalar proof/replay pins of (`ex:cas:lattice-selection-scalar-baseline`) remain unchanged.

**Rule (Whole original-box affine replay)** · `rule:cas:lattice-affine-box`

`Cas::check_lattice_box_enclosure` checks a `LatticeBoxEnclosure` against the admitted original basis and exact homogeneous inverse, replays the original E through (`rule:cas:lattice-original-box`), and validates scalar enclosures of every inverse coefficient and translation entry. Exact outward products and sums check that the entire transformed E lies in the proposed H, retaining the determinant and both inverse proof roots (`test:integration:lattice-affine-boxes`), (`test:integration:lattice-affine-box-skew`). Irrational entries retain their exact expressions and checked Machin origins; an interval reciprocal meeting zero refuses even when the basis already has symbolic nonsingularity evidence (`test:integration:lattice-affine-box-reciprocal`), (`rule:cas:decision-enclosure-replay`). The returned `CheckedLatticeBoxEnclosure` is local evidence without portable vector or tuple-selection authority.

**Rule (Direct original-affine-expression replay)** · `rule:cas:lattice-coordinate-box`

`Cas::check_lattice_coordinate_enclosure` checks a `LatticeCoordinateEnclosure` against the original q and admitted inverse. Each declared coordinate expression must start at its exact inverse translation entry and add every ordered inverse-coefficient/original-coordinate product, including zero terms; scalar replay then validates its rational box (`test:integration:lattice-direct-coordinate-boxes`). This distinct form can prove exact phase cancellation and a sharper H without asserting containment of an earlier E. A standalone scalar surrogate or changed original q cannot replace that affine correspondence (`test:integration:lattice-direct-coordinate-correspondence`), (`test:integration:lattice-direct-coordinate-original-target`). The local receipt retains all original syntax, scalar origins and basis proof roots under (`rule:cas:lattice-basis-evidence`), and grants no portable vector witness or selected tuple.

**Rule (Complete coefficient reuse and affine refusals)** · `rule:cas:lattice-affine-box-refusal`

Multidimensional transport reuses scalar validation only for identical complete encoded contracts within that operation: original expression, context, family, endpoints, origin and full Machin data all belong to the charged key. The first occurrence, including an exact zero, still undergoes original-expression replay; changed repeated bounds, sums or origins refuse at their actual checker (`test:integration:lattice-affine-box-reuse-identity`). One-coordinate transforms retain direct scalar validation without reuse-key costs. Changed inverses, offsets, operand order or original targets refuse (`test:integration:lattice-affine-box-identities`), and replacing the wide torus transform by a sharper point box refuses (`test:integration:lattice-affine-box-whole-source`). These enforce whole-source containment in (`rule:cas:lattice-affine-box`) independently of the direct route in (`rule:cas:lattice-coordinate-box`).

**Example (Measured affine transport owners)** · `ex:cas:lattice-affine-box-costs`

Complete original-box transport costs 119,460 Work for the wide torus, 119,228 for its narrow twin, 114,507 for phase wrap, 113,523 for wrap straddle, 80,652 for scalar LC and 74,885 for the translated rational skew fixture. Returned ownership is respectively 8,728, 8,720, 4,508, 4,516, 3,948 and 7,648 logical bytes (`test:integration:lattice-affine-box-costs`). Each Work figure has a literal `N`/`N−1` check including 37 prior Work and unchanged graph snapshots (`test:integration:lattice-affine-box-work`). These are local enclosure checks after basis admission, including original replay; proof construction and fresh witness replay are not implemented by these receipts. Existing scalar and original-box pins remain unchanged (`ex:cas:lattice-selection-scalar-baseline`), (`ex:cas:lattice-original-box-costs`).

**Example (Measured coefficient replay and route choice)** · `ex:cas:lattice-enclosure-reuse-costs`

A temporary failing phase split measured 137,012 coefficient-validation Work within the original 184,357-Work wide-torus transform; complete-contract reuse removes 65,100 Work, with later same-store Machin citations additionally reducing the phase paths under (`def:cas:pi-bound-cache`), (`ex:cas:lattice-affine-box-costs`), (`rule:cas:lattice-affine-box-refusal`). Direct affine-expression replay costs 202,027 Work for either torus fixture with 3,440 retained bytes, 60,967/59,687 for phase wrap/straddle with 1,560 bytes, and 83,285 for scalar LC with 2,104 bytes (`test:integration:lattice-direct-coordinate-costs`). Literal `N`/`N−1` checks include 37 prior Work (`test:integration:lattice-direct-coordinate-work`). Direct phase replay is cheaper than transporting E, while direct torus replay is more expensive; the producer's route choice preserves the distinct judgments of (`rule:cas:lattice-affine-box`), (`rule:cas:lattice-coordinate-box`).

**Theorem (Certified lattice tuple selection)** · `thm:cas:decision-lattice-floor-selection`

Formal schema `decision.lattice-floor-selection`, version 1. The original lattice target belongs to the unique half-open cell indexed by the exact ordered Integer tuple. Required premises: Identical checked affine cover, complete original-target affine enclosure, exact tuple membership in every declared index range and strict whole-box floor cuts, retaining all qualified cover hypotheses. Standing: Lemma; instances are CAS-checked.

**Assumption (Selected lattice tuple)** · `assum:cas:hyp-lattice-selection`

Formal hypothesis `hyp.lattice-selection`, version 1. The original lattice target belongs to the half-open cell indexed by the exact ordered Integer tuple. Required premises: Complete affine cover question, original target and ordered Integer literals; a retained statement alone confers no certified tuple-selection authority. Standing: Hypothesis; every undischarged use remains conditional.

**Rule (Named original-target tuple selection)** · `rule:cas:lattice-tuple-selection`

`Cas::prove_lattice_selection` checks one exact ordered Integer tuple against the identical retained affine cover of (`rule:cas:lattice-cover`), with every coordinate in its declared range. It replays either original-target enclosure form of (`rule:cas:lattice-affine-box`), (`rule:cas:lattice-coordinate-box`), then checks each included lower face and strictly excluded upper face before publishing the finite theorem of (`thm:cas:decision-lattice-floor-selection`). Fresh inspection retains the complete cover premise, qualified parameter assumptions and actual Machin dependency (`test:integration:lattice-tuple-selection`). No cell enumeration or executable Integer conversion participates in selection.

**Rule (Original identity and atomic tuple refusals)** · `rule:cas:lattice-tuple-identity`

Expected-claim replay matches the entire original question and target, even when the candidate tuple is unchanged (`test:integration:lattice-tuple-expected-target`). Missing coordinates, Real literals offered as Integers, a changed original target and excluded parameter-range values refuse at their actual typed-role or range checker (`test:integration:lattice-tuple-refusals`). Whole-box torus and phase straddles preserve graph counts and canonical snapshots without publishing a tuple prefix (`test:integration:lattice-tuple-straddles`). These checks constrain the selected proposition of (`rule:cas:lattice-tuple-selection`) independently of producer choice.

**Example (Torus, wrap, scalar and grid tuple fixtures)** · `ex:cas:lattice-tuple-fixtures`

For `B = 2π·I_2` and `q = (20,10)`, the narrow original box `[19,20] × [9,10]` selects `(3,1)`, whereas `[18,21] × [9,10]` refuses the whole tuple. The phase target `5π/2` in `[15/2,8]` selects 1, the original `10/Pi` box selects 3, and the rational quantization grid selects `(2,3)` (`test:integration:lattice-tuple-selection`), (`test:integration:lattice-tuple-straddles`). For `q = 2π`, transporting `[6,13/2]` cannot select; independently replaying the exact original affine expression as singleton `{1}` selects its owned face (`test:integration:lattice-tuple-direct-selection`). A literal surrogate cannot replace that expression (`test:integration:lattice-tuple-direct-refusal`), preserving the distinct evidence contracts of (`rule:cas:lattice-affine-box`), (`rule:cas:lattice-coordinate-box`).

**Rule (Portable cover identity sharing)** · `rule:cas:lattice-tuple-wire-sharing`

The new portable tuple proposition references the complete cover proposition already retained by its checked premise, rather than encoding that question twice. Local structural identity and caller expected claims still include every original cover field, and fresh replay still requires the independently checked matching cover application (`rule:cas:lattice-tuple-selection`), (`test:integration:lattice-tuple-expected-target`). The original coordinate and coefficient certificates remain explicit replay evidence; statement sharing supplies no authority by itself (`assum:cas:hyp-lattice-selection`). Existing statement encodings and unrelated cost paths are unchanged.

**Example (Tuple proof and fresh inspection costs)** · `ex:cas:lattice-tuple-costs`

After prerequisite cover admission, original-box tuple proof/fresh inspection cost 404,494/4,004 Work for the narrow torus, 381,534/4,120 for phase wrap, 313,394/3,575 for scalar LC and 335,761/3,745 for the quantization grid; their witnesses contain 4,004, 4,120, 3,575 and 3,745 bytes respectively (`test:integration:lattice-tuple-work`). Direct-H proof/fresh inspection costs are 456,771/4,113 for torus, 303,859/4,042 for phase wrap, 295,332/3,872 for the owned wrap face, 305,303/3,619 for scalar LC and 334,650/3,862 for grid, with 4,113, 4,042, 3,872, 3,619 and 3,862 witness bytes (`test:integration:lattice-tuple-direct-work`). Each owner has literal `N`/`N−1` boundaries including 37 prior Work, unchanged caller limits and atomic graph refusal, enforcing (`rule:cas:lattice-tuple-identity`); scalar proof and replay pins are measured separately in (`ex:cas:lattice-selection-scalar-baseline`).

**Example (Measured sealing split and remaining wire cost)** · `ex:cas:lattice-tuple-sealing`

Deliberately failing probes separate record size from repeated ordering work for the scalar, grid and reduced-skew witnesses of (`ex:cas:wire-scalar-sealing`), (`ex:cas:wire-grid-sealing`), (`ex:cas:wire-skew-sealing`). The earlier narrow-torus split is reproduced: two application copies cost 13,978 Work, root/discovery keys 1,456, record description 18,836, footprint 120,192, ordering 54,829 and envelope 4,004, totalling 213,295 Work across 74 records (`ex:cas:lattice-tuple-costs`). Its symbolic payload is 3,080 bytes with 277 references; ordering comprises 2,775 scans, 44,861 key Work, 3,080 payload-copy Work, 219 unordered-set Work and 3,894 framed-record bytes. There are 2,256 readiness attempts and 522 descriptor comparisons examining 3,986 logical bytes through the first difference. The footprint is additive in payload bytes and references; repeated readiness work, rather than footprint recomputation, causes the ordering growth identified in (`arg:cas:wire-footprint-scaling`), (`arg:cas:wire-ordering-scaling`).

**Example (Scalar sealing measurement)** · `ex:cas:wire-scalar-sealing`

The nonnegative `10/Pi` fixture retains 36 records with 1,084 symbolic payload bytes and 98 references, producing 1,480 framed-record bytes and the unchanged 1,562-byte witness (`test:integration:integer-family-pi-selection`), (`ex:cas:lattice-selection-scalar-baseline`). Two application copies cost 3,736 Work, root/discovery keys 423, record description 4,864, footprint 42,432, ordering 8,608 and envelope 1,562: 61,627 sealing Work. Ordering splits into 666 scans, 5,266 readiness-key Work, 1,084 payload-copy Work, 112 unordered-set Work and 1,480 framed-byte Work. It attempts readiness 571 times and makes 98 descriptor comparisons examining 781 logical bytes through the first difference. Current proof/fresh-inspection Work is 3/1,562 under the existing exact boundary tests (`test:integration:integer-family-pi-costs`), (`test:integration:integer-family-pi-resources`).

**Example (Grid sealing measurement)** · `ex:cas:wire-grid-sealing`

The cited floor-grid fixture retains 71 records with 2,854 symbolic payload bytes and 264 references, producing 3,635 framed-record bytes and the unchanged 3,745-byte witness (`test:integration:lattice-tuple-selection`), (`ex:cas:lattice-tuple-costs`). Two application copies cost 12,004 Work, root/discovery keys 1,456, record description 17,192, footprint 113,248, ordering 52,244 and envelope 3,745: 199,889 sealing Work. Ordering splits into 2,556 scans, 42,980 readiness-key Work, 2,854 payload-copy Work, 219 unordered-set Work and 3,635 framed-byte Work. It attempts readiness 2,059 times and makes 500 descriptor comparisons examining 4,226 logical bytes through the first difference. Current proof/fresh-inspection Work is 335,761/3,745 under the existing exact boundary test (`test:integration:lattice-tuple-work`).

**Example (Reduced-skew sealing measurement)** · `ex:cas:wire-skew-sealing`

The reduced-skew nearest fixture retains 83 records with 3,882 symbolic payload bytes and 368 references, producing 4,795 framed-record bytes and the unchanged 4,905-byte witness (`test:integration:lattice-reduced-skew`), (`test:integration:lattice-reduced-work`). Two application copies cost 22,578 Work, root/discovery keys 1,847, record description 26,317, footprint 156,320, ordering 76,333 and envelope 4,905: 288,300 sealing Work. Ordering splits into 3,486 scans, 63,874 readiness-key Work, 3,882 payload-copy Work, 296 unordered-set Work and 4,795 framed-byte Work. It attempts readiness 2,898 times and makes 592 descriptor comparisons examining 5,626 logical bytes through the first difference. Current proof/fresh-inspection Work is 695,924/4,905 under the existing exact boundary test (`test:integration:lattice-reduced-work`).

**Argument (Additive retained-record allowance)** · `arg:cas:wire-footprint-scaling`

For total symbolic payload P and reference count R, `wire_memo::footprint` contributes exactly `16*P + 256*R` Work on the uncached sealing route. Each record is charged once; `gather` adds its allowance to a running retained total and checks that total without charging it again. Both footprint evaluations per uncached record inspect lengths in constant time, so neither walks the previous retained set. The scalar, grid and reduced-skew observations give 1,178.67, 1,595.04 and 1,883.37 footprint Work per record, but only 39.14, 39.68 and 40.27 per symbolic payload byte (`ex:cas:wire-scalar-sealing`), (`ex:cas:wire-grid-sealing`), (`ex:cas:wire-skew-sealing`). The larger per-record charge follows larger payloads and more references; it is not evidence of a superlinear footprint algorithm. The additive allowance and its Work charge are unchanged; the owned-buffer census of (`ex:cas:wire-owned-source-census`) found a preexisting memory undercount and motivates compact entity storage. Shared-record hits retain their separate lookup and dependency-copy contract (`test:crate:canonical-record-memo-reuses-complete-node`), (`test:crate:canonical-record-memo-is-local-to-reading-services`).

**Example (Owned source-record storage before compaction)** · `ex:cas:wire-owned-source-census`

At the end of `gather`, sealing owns the newly allocated `Record` payloads and reference arrays; these buffers are not borrowed from the existing CAS graph. The old inline `Entity` occupied 240 bytes, including the ordinary object variant, and also enlarged every optional record-space field. Deliberately failing capacity probes measured source shells, payload capacities and reference capacities alone at 50,788 bytes for 36 scalar records, 132,828 for 71 grid records, 137,508 for 74 torus records and 181,564 for 83 reduced-skew records. These simultaneous lower bounds already exceed their respective 42,432, 113,248, 120,192 and 156,320 allowances, independently of omitted deep allocations (`ex:cas:wire-scalar-sealing`), (`ex:cas:wire-grid-sealing`), (`ex:cas:lattice-tuple-sealing`), (`ex:cas:wire-skew-sealing`). Additivity of the accounting formula therefore did not establish that it bounded actual retained memory (`arg:cas:wire-footprint-scaling`).

**Example (Compact synthetic entities with unchanged accounting)** · `ex:cas:wire-compact-source-census`

Boxing the guarded, statement and conclusion variants preserves every field while reducing `Entity` from 240 to 16 bytes and `Record` to 120 bytes on the measured host (`test:unit:wire-entity-reference-storage`). Ordinary object references stay inline. Source shells, payload/reference capacities, boxed synthetic shells and residual/hypothesis vectors, set/row vectors and synthetic lookup-key capacities sum to 12,196 bytes for the scalar fixture, 29,740 for grid, 31,348 for torus and 38,540 for reduced skew. The corresponding inline/payload/reference components fall to 9,572, 22,844, 24,164 and 30,364 bytes (`ex:cas:wire-owned-source-census`). The footprint charges, all existing Work and byte-length pins, canonical ordering and replay judgments remain unchanged; the exact selection boundaries still apply (`test:integration:integer-family-pi-resources`), (`test:integration:lattice-tuple-work`), (`test:integration:lattice-reduced-work`).

**Caveat (Retained-memory census coverage)** · `cav:cas:wire-retained-memory-audit`

The sums in (`ex:cas:wire-compact-source-census`) exclude deep statement-owned payloads, tree-node and allocator overhead, framed descriptor copies and temporary worklists. They establish the storage reduction and remove the demonstrated shallow-source counterexample; they are not a complete proof of a simultaneous retained-memory upper bound for every witness. A replacement ordering index must account for its own live tables, keys and queues in addition to these source records before claiming the unchanged allowance suffices (`arg:cas:wire-footprint-scaling`), (`arg:cas:wire-ordering-scaling`).

**Argument (Repeated readiness and full-byte comparison)** · `arg:cas:wire-ordering-scaling`

`take_ready` visits all remaining records before each content-class assignment, charging one Work for each visit. With no tied ready records this is exactly `n*(n+1)/2`, namely 666, 2,556 and 3,486 scans for the measured 36, 71 and 83 records. Every ready record with the least complete descriptor is assigned the same index in that pass, so duplicate keys release all their parents before the next selection and reduce the remaining scan count (`test:unit:ordering-tied-leaves-ignore-allocation-order`). A not-yet-ready record retries `key` for each dependency through its first missing dependency, re-encoding synthetic keys on every attempt; this accounts for 5,266, 42,980 and 63,874 Work, about 61 %, 82 % and 84 % of ordering (`ex:cas:wire-scalar-sealing`), (`ex:cas:wire-grid-sealing`), (`ex:cas:wire-skew-sealing`). Ready descriptors are encoded once and retained (`test:unit:ready-descriptor-reuse-keeps-exact-bytes`), but minimum selection still compares complete encoded records; there is no additional Work charge per compared byte. Unordered dependency sorts instead precharge their member count times the parent's payload length, independently of actual comparison count; no certificate-row sorting occurs in these three fixtures. Descriptor comparisons can therefore grow with common-prefix length even when charged Work does not. The observed ordering costs per symbolic payload byte are 7.94, 18.31 and 19.66; the exact quadratic scan count and repeated key construction explain why this route remains an optimization obligation. Any replacement must preserve full structural ordering, including child-reference order and late payload differences (`test:unit:ready-reference-order`), (`test:unit:ready-descriptor-reuse-separates-content`). A measured indexed alternative, the argument that it preserves this order and the conditions for adopting it are (`ex:cas:wire-indexed-ordering-costs`), (`arg:cas:wire-indexed-ordering-equivalence`), (`req:cas:wire-indexed-ordering`).

**Example (Indexed readiness ordering measurement)** · `ex:cas:wire-indexed-ordering-costs`

An indexed readiness ordering, not implemented in this crate, resolves every dependency slot once, counts each record's distinct unassigned children, notifies each distinct child–parent edge once and keeps ready descriptors in a binary minimum heap ordered by exact compact keys: a sixteen-byte prefix, refined by an interned balanced tree of eight-byte words only when two distinct descriptors share that prefix. Earlier deliberately failing probes of that ordering measured 3,179 ordering Work for the 36-record scalar witness, 8,754 for the 71-record grid, 9,280 for the 74-record torus and 11,467 for the 83-record reduced skew, against 8,608, 52,244, 54,829 and 76,333 on the scan route, reductions by factors of 2.7, 6.0, 5.9 and 6.7 (`ex:cas:wire-scalar-sealing`), (`ex:cas:wire-grid-sealing`), (`ex:cas:lattice-tuple-sealing`), (`ex:cas:wire-skew-sealing`). Dependency-key construction, framing, key preparation, heap comparisons and distinct-parent notification cost 225, 2,567, 192, 98 and 97 Work for the scalar witness, 1,012, 6,492, 714, 325 and 211 for the grid, 1,012, 6,977, 725, 346 and 220 for the torus, and 1,287, 8,681, 847, 400 and 252 for the reduced skew. In workspace runs with 2,204 passing and 110 failing tests, every table sealed before a test stopped matched the scan route byte for byte and index for index, the scan route running on its own enlarged ledger; tables behind a failing cost assertion were not reached. A partial census of live bytes, counting key-index capacities, links, framed copies, shallow sources and estimated metadata but not deep source allocations or complete container and allocator overhead, gave 37,180, 83,953, 86,778 and 105,221 bytes against the unchanged 42,432, 113,248, 120,192 and 156,320 allowances (`arg:cas:wire-footprint-scaling`), (`cav:cas:wire-retained-memory-audit`). The first dependency inventory of the matrix LC acceptance fixture, seven records and 786 bytes sealed through `Cas::reading_dependencies`, rose from 71,986 to 72,024 Work with both eight- and sixteen-byte prefixes; its test stops at that first inventory, so the rise is a lower bound on the small-table cost.

**Argument (Indexed readiness preserves the canonical order)** · `arg:cas:wire-indexed-ordering-equivalence`

The scan route of (`arg:cas:wire-ordering-scaling`) selects at each step the least complete descriptor among records whose references and optional space are all assigned, and assigns every ready record with that descriptor to one index before selecting again. An indexed route reproduces that content-only sequence when four properties hold. A record enters the heap exactly when its last distinct child is assigned, and all notifications from a tied content class complete before the next selection, so the heap holds the scan route's ready set at every selection; counting certificate-row members as children changes nothing for current records, because each member is a reference of the cover statement that its application references and is therefore assigned first. Heap comparisons order exactly as complete descriptor bytes: unequal prefixes decide, equal prefixes compare interned word trees whose node identities are exact child pairs rather than digests, and byte length decides a common prefix. Byte-identical candidates coalesce as a whole class: insertion serials, store tokens and discovery order never decide which parents become ready first. Reversing the serials of tied leaves beneath distinct lower-sorting parents preserves the complete table (`test:unit:ordering-tied-leaves-ignore-allocation-order`). Unordered sets and certificate rows sort by the same exact comparison with a stable sort, preserving child-reference order and late payload differences (`test:unit:ready-reference-order`), (`test:unit:ready-descriptor-reuse-separates-content`). Comparing the two routes on sealed tables, as in (`ex:cas:wire-indexed-ordering-costs`), checks these properties only on the tables a test suite reaches: it cannot establish allocation-order independence without permuted constructions, nor cover any refusal path, because a refusal publishes no table.

**Requirement (Indexed ordering adoption)** · `req:cas:wire-indexed-ordering`

Canonical ordering keeps the scan route of (`arg:cas:wire-ordering-scaling`) until a replacement meets the conditions below. Resolving each dependency once while keeping the scan selection is a separable first step: the scan route already computes every dependency key on each record's successful readiness attempt, so one resolution pass charges no more Work on any table and leaves the bytes unchanged, and on the measured witnesses it replaces 5,266, 42,980, 44,861 and 63,874 Work of repeated readiness keys with 225, 1,012, 1,012 and 1,287 (`ex:cas:wire-indexed-ordering-costs`). The heap and compact keys add the remaining measured saving only after five conditions hold. Memory: a complete simultaneous retained-memory bound for sealing covers deep source payloads, every retained descriptor copy, interning tables at capacity, adjacency lists, the heap and temporary framing and sorting buffers within the allowance of (`arg:cas:wire-footprint-scaling`), as (`cav:cas:wire-retained-memory-audit`) requires; the partial census already counts 37,180 of the scalar witness's 42,432 allowance bytes. Pins: every Work pin and literal `N`/`N−1` boundary in the workspace is measured to completion, and falling figures are updated in the same change with their old and new values; a rise is admitted only with a per-table attribution to fixed heap, key and notification cost or to key preparation that charges comparison work the scan route performs uncharged, and the first inventory rise of (`ex:cas:wire-indexed-ordering-costs`) is only a lower bound. Charges: a metered sort keeps a comparator that is a total order on every path, so Work is charged before or after a pure sort and never refused inside it; certificate-row reordering charges at least the bytes it copies out and back, and unordered-set sorts charge their element copies, amending (`arg:cas:wire-ordering-scaling`). Verification: byte and index identity with the scan route on every table the complete suite seals, including set and row permutations; a Work-limit sweep through every charged unit of ordering, on tables with sets large enough to leave the standard sort's small-input path, that refuses without panic or partial output; and byte-identical records under distinct keys, with all tied ready records assigned together before any parent selection, independently of insertion serials, store tokens and discovery order (`test:unit:ordering-refuses-below-every-work-boundary`), (`test:unit:ordering-coalesces-identical-records`), (`test:unit:ordering-tied-leaves-ignore-allocation-order`); the comparison runs as a test, not behind debug assertions or environment variables (`arg:cas:wire-indexed-ordering-equivalence`). Structure: no measurement observer or environment read remains in production code, and link construction, seeding, assignment and notification stay separate functions within the 100-line limit.

**Example (Nearest-lane floor baselines)** · `ex:cas:lattice-nearest-floor-baseline`

The deliberately failing nearest-lane probe measured floor proof/fresh inspection at 335,761/3,745 Work for the quantization grid and 502,624/4,638 for the three-dimensional skew crystal; their sealed statements contain 3,745/4,638 bytes and 71/82 records respectively. Permanent literal `N`/`N−1` checks include 37 prior Work and unchanged limits; grid refusal preserves the full graph snapshot, while skew refusal preserves graph counts and retained cover bytes (`test:integration:lattice-nearest-floor-work`). A failed snapshot probe found a 2,517,768-Work initial edge-ordering charge for the skew setup, above the unchanged default; the cheaper skew invariant avoids charging that unrelated test snapshot. The grid exactly retains (`ex:cas:lattice-tuple-costs`); the skew fixture adds a third coordinate and selects `(0,0,0)` under floor. These measurements establish the baseline for the reuse argument of (`arg:cas:lattice-nearest-reuse`), without claiming nearest selection for a skew basis.

**Argument (Shared machinery for a second lattice convention)** · `arg:cas:lattice-nearest-reuse`

The original-target validators and exact range checks of (`rule:cas:lattice-tuple-selection`) do not depend on cell ownership. A nearest statement can retain their question, enclosure and cover dependencies while selecting its own checked cuts and formal schema; its proposition must remain distinct from floor selection. Prepared evidence, atomic publication and borrowed undecided results can share (`rule:cas:lattice-tuple-undecided`), and exact reconstruction and coordinate capacity can share (`rule:cas:lattice-exact-outputs`), (`rule:cas:lattice-coordinate-capacity`). The additional orthogonality or reduction checks belong only to nearest calls, preserving floor serialization and the literal costs of (`ex:cas:lattice-tuple-costs`).

**Theorem (Certified orthogonal nearest tuple)** · `thm:cas:decision-lattice-orthogonal-nearest-selection`

Formal schema `decision.lattice-orthogonal-nearest-selection`, version 1. The original target belongs to the nearest lattice cell of the exact ordered Integer tuple, with simultaneous ties owned by the greatest original index. Required premises: Identical checked affine basis and range evidence, exact positive diagonal Gram matrix, complete original-target enclosure and whole-box shifted floor cuts, retaining all qualified hypotheses. Standing: Lemma; instances are CAS-checked.

**Assumption (Nearest lattice tuple)** · `assum:cas:hyp-lattice-nearest-selection`

Formal hypothesis `hyp.lattice-nearest-selection`, version 1. The original target belongs to the nearest lattice cell indexed by the exact ordered Integer tuple, with ties owned by the greatest original index. Required premises: Original basis, offset, context, range, target and ordered Integer literals in the Euclidean coordinate metric; a retained statement alone confers no nearest-selection authority. Standing: Hypothesis; every undischarged use remains conditional.

**Rule (Rational orthogonal nearest selection)** · `rule:cas:lattice-orthogonal-nearest`

`Cas::prove_lattice_nearest_selection` publishes the distinct `Statement::LatticeNearestSelection` under (`thm:cas:decision-lattice-orthogonal-nearest-selection`). The checker replays every original basis entry to an exact rational, checks every off-diagonal Gram entry is zero and every diagonal entry is strictly positive, then applies the whole-box tests of (`rule:cas:lattice-tuple-selection`) to `H + (1/2,…,1/2)`. Both enclosure forms retain their original-target replay. Equal distances select the greater original Integer in every tied coordinate, including simultaneous ties (`test:integration:lattice-nearest-ties`). Nonrational basis entries and uncertified skew bases refuse this plain-enclosure route (`test:integration:lattice-nearest-skew-refusal`); a supplied integral transport uses the separately checked route of (`rule:cas:lattice-reduced-nearest`). Symbolic orthogonality remains unsupported.

**Rule (Nearest evidence shares attempts and exact outputs)** · `rule:cas:lattice-nearest-results`

`Cas::prepare_lattice_nearest_selection` validates orthogonality and complete evidence before cuts, retains `LatticeConvention::Nearest`, and uses the same typed undecided result and atomic publication as (`rule:cas:lattice-tuple-undecided`). Its floor-only `cut` accessor returns no floor cut; the retained enclosure and candidate expose the pending shifted tests. A valid box crossing a nearest face stays undecided (`test:integration:lattice-nearest-undecided`). Complete nearest witnesses reuse the exact outputs and coordinate consumers of (`rule:cas:lattice-exact-outputs`), (`rule:cas:lattice-coordinate-capacity`); fresh replay authenticates the distinct convention even when grid floor and nearest return the same tuple (`test:integration:lattice-nearest-convention`).

**Example (Orthogonal nearest owner costs)** · `ex:cas:lattice-nearest-costs`

For the ordinary grid, first-coordinate tie and simultaneous tie respectively, selection proof/fresh inspection cost 364,997/3,745, 361,453/3,700 and 365,101/3,745 Work; witness sizes are 3,745/3,700/3,745 bytes with 71/70/71 records. Complete prepared-attempt costs are 122,597/120,933/123,149 Work, including cover and role checks, Gram replay, full original-target enclosure replay and range membership; these are not isolated Gram costs. Exact outputs/fresh reconstruction inspection cost 12,916/1,389, 12,791/1,292 and 13,059/1,389 Work; reconstruction witnesses contain 1,389/1,292/1,389 bytes and 29/27/29 records. Every owner has literal `N`/`N−1` checks with 37 prior Work, unchanged limits and atomic refusal (`test:integration:lattice-nearest-work`). The grid adds 29,224 selection Work to (`ex:cas:lattice-nearest-floor-baseline`) with identical record and byte counts, while its output costs remain those of (`ex:cas:lattice-output-costs`).

**Theorem (Certified unimodular orthogonal reduction)** · `thm:cas:decision-lattice-reduced-nearest-selection`

Formal schema `decision.lattice-reduced-nearest-selection`, version 1. The original target belongs to the nearest lattice cell of the exact original Integer tuple after a checked unimodular orthogonal reduction, with original-index tie ownership. Required premises: Identical checked affine basis and range evidence, integral two-sided inverse matrices U and W, positive diagonal Gram matrix of B*U, original k = U*m, complete original-target enclosure transported through W, and whole-box nearest cuts oriented by the first nonzero original entry of each U column. Standing: Lemma; instances are CAS-checked.

**Rule (Supplied integral transport to an orthogonal basis)** · `rule:cas:lattice-reduced-nearest`

`LatticeEnclosure::Reduced` wraps either existing enclosure form with supplied row-major integral U and W and a reduced Integer tuple m. The checker proves `U·W = W·U = I`, so their Integer determinants multiply to 1 and `det U = ±1`; it then computes `B·U` exactly, checks its positive diagonal Gram matrix, and checks original `k = U·m` under (`thm:cas:decision-lattice-reduced-nearest-selection`). The same original enclosure is replayed before exact outward mapping of H through W and whole-box nearest cuts. Both original and direct-coordinate forms retain exact qualified hypotheses and actual Machin citations through fresh replay; the identity-transport scope fixtures add no records to their floor closures (`test:integration:lattice-reduced-replay-scope`). No reduction algorithm, extra reduced cover or matrix graph is constructed. Missing entries, nonintegral coefficients, false inverses, wrong transported candidates and a still-skew reduced basis refuse at their actual checkers (`test:integration:lattice-reduced-refusals`).

**Argument (Independent reduced ties preserve original lexicographic order)** · `arg:cas:lattice-reduced-ties`

For tied reduced coordinates, all minimizing original indices have the form `k₀ + Σ s_i·U_i` with `s_i ∈ {0,1}`. Lexicographic order is translation-invariant, so replacing any excluded lex-positive column by inclusion, or any included lex-negative column by exclusion, strictly increases the original index independently of other choices. Therefore the greatest tuple includes exactly the columns whose first nonzero original entry is positive. The corresponding reduced cell includes its lower half face for a positive column and its upper half face for a negative column, as checked by (`thm:cas:decision-lattice-reduced-nearest-selection`). In the skew fixture U's first two columns lead in the same original coordinate with opposite signs; at reduced coordinates `(1/2,1/2,1/10)`, m = `(1,0,0)` gives the owned original k = `(1,0,0)`, while silently rounding to m = `(1,1,0)` and original k = `(0,1,0)` refuses (`test:integration:lattice-reduced-tie-order`).

**Example (Skew crystal exact nearest output)** · `ex:cas:lattice-reduced-skew`

For `B = [[1,1,0],[0,1,0],[0,0,1]]` and `q = (3/5,2/5,1/10)`, supplied `U = [[1,−1,0],[0,1,0],[0,0,1]]` and W = B satisfy (`rule:cas:lattice-reduced-nearest`) with `B·U = I₃`. The checker selects m = k = `(1,0,0)`, replays the portable nearest statement freshly, and uses the shared output owner to prove representative `(−2/5,2/5,1/10)` exactly (`test:integration:lattice-reduced-skew`), (`rule:cas:lattice-exact-outputs`). The uncertified coordinate-rounding zero candidate still refuses (`test:integration:lattice-nearest-skew-refusal`).

**Example (Measured reduced nearest owners)** · `ex:cas:lattice-reduced-costs`

For the original skew crystal and its simultaneous-tie variant of (`ex:cas:lattice-reduced-skew`), (`arg:cas:lattice-reduced-ties`), selection proof/fresh replay cost 695,924/4,905 and 684,880/4,853 Work. Complete preparation costs 311,558 and 303,908; exact outputs/fresh identity replay cost 19,651/1,604 and 19,651/1,554. Selection witnesses contain 4,905/4,853 bytes and 83/82 records; reconstruction witnesses contain 1,604/1,554 bytes and 33/32 records. Every owner has literal `N`/`N−1` boundaries including 37 prior Work, unchanged limits, graph-count rollback and unchanged retained cover bytes (`test:integration:lattice-reduced-work`). Original skew reduction adds 193,273 proof Work, 215,439 fresh-replay Work and one sealed record to its floor baseline in (`ex:cas:lattice-nearest-floor-baseline`); the floor and orthogonal nearest fixture outcomes and witness sizes remain unchanged.

**Requirement (Remaining general nearest certificates)** · `req:cas:lattice-general-nearest`

The supplied reduction of (`rule:cas:lattice-reduced-nearest`) certifies the orthogonal reduced subset only. A basis whose reduced Gram matrix remains non-diagonal still refuses (`test:integration:lattice-reduced-refusals`). A rational radius bounding the enclosure's residual, a certified-inverse proof of complete finite competitor enumeration, all exact affine distance comparisons with original-index strictness, and symbolic nonrational orthogonality remain unimplemented. No nearby-vector sample or reduction claim replaces those proofs; no basis reduction search is performed. The existing typed attempts and exact outputs of (`rule:cas:lattice-nearest-results`) do not grant those missing certificates.

**Requirement (Remaining tuple result owners)** · `req:cas:lattice-tuple-results`

The implemented theorem of (`rule:cas:lattice-tuple-selection`) supplies the typed local handoff of (`rule:cas:lattice-tuple-undecided`), exact paired descriptors of (`rule:cas:lattice-exact-outputs`) and separate coordinate consumers of (`rule:cas:lattice-coordinate-capacity`). Rational orthogonal nearest selection and its shared results are implemented under (`rule:cas:lattice-orthogonal-nearest`), (`rule:cas:lattice-nearest-results`). Supplied unimodular transport to an orthogonal basis is implemented under (`rule:cas:lattice-reduced-nearest`). Complete competitors, symbolic orthogonality, scalar specialization, general replay origins, refinement policy, portable undecided evidence, physical bindings and live publication retain their separate owners. These contracts certify mathematical selection and exact reconstruction; physical interpretation and aggregate executable shape/allocation checks remain with their consuming owners.

**Rule (Prepared evidence and typed undecided handoff)** · `rule:cas:lattice-tuple-undecided`

`Cas::prepare_lattice_selection` validates the complete cover, original target, enclosure and candidate range before any cut. Its sealed local `CheckedLatticeAttempt` retains the full question, valid E/H or independently replayed direct H, original cover proof and cumulative preparation Work. The explicit `NamedTupleSingleEnclosure` policy exposes each attempted coordinate cut and the pending whole-box-cuts and portable-witness obligations (`test:integration:lattice-tuple-undecided-evidence`). `Cas::select_lattice_attempt` returns a complete witness or typed `BoundaryIntersection`/`DecisionBudgetExhausted` with borrowed valid evidence, the exact fault and cumulative decision-ledger Work, preserving (`rule:cas:lattice-tuple-selection`), (`rule:cas:lattice-tuple-identity`). A successfully prepared torus or phase attempt retains its independently checked Machin node even when the later cut returns `BoundaryIntersection`; that typed undecided result preserves valid evidence and is not a refused preparation (`test:integration:lattice-tuple-undecided-evidence`), (`rule:cas:pi-graph-publication`). No coordinate becomes a selected descriptor before the complete witness exists.

**Rule (Attempt refusal and monotone resource evidence)** · `rule:cas:lattice-tuple-attempt-refusal`

Malformed original boxes refuse during preparation at the scalar enclosure checker; foreign local receipts refuse at handle authentication, so neither becomes an undecided result (`test:integration:lattice-tuple-attempt-refusals`). Exhaustion before checking and at the final publication boundary returns the same borrowed evidence without changing graph counts, canonical bytes or caller limits; a later permitted retry can select (`test:integration:lattice-tuple-undecided-budget`). The fixed-policy evidence of (`rule:cas:lattice-tuple-undecided`) grants no complement membership, fallback index, implicit refinement or independently selected coordinate. Unsupported replay still refuses preparation; refinement-exhausted and graph-continuation outcomes remain separate owner work.

**Example (Prepared attempt Work boundaries)** · `ex:cas:lattice-tuple-attempt-costs`

Preparing the wide torus, narrow torus, phase wrap, wrap straddle, scalar LC and grid costs 144,900, 144,610, 132,583, 131,657, 97,113 and 95,505 Work respectively. Each has a literal `N`/`N−1` boundary including 37 prior Work; successful preparation admits one Machin node where its enclosure requires that certificate, while refusal preserves the original canonical graph (`test:integration:lattice-tuple-attempt-work`), (`rule:cas:pi-graph-publication`). Independent cold proof/fresh inspection costs remain those of (`ex:cas:lattice-tuple-costs`). After preparation in the same store, narrow-torus selection costs 386,848 Work, with a 387,025/387,024 boundary including 37 prior Work, because it cites the already checked Machin certificate (`test:integration:lattice-tuple-undecided-budget`), (`def:cas:pi-bound-cache`). A caller reusing one ledger sees preparation and selection costs accumulate; the retained receipt separately records preparation Work under (`rule:cas:lattice-tuple-undecided`).

**Rule (Exact selected tuple and representative)** · `rule:cas:lattice-exact-outputs`

`Cas::lattice_selection_outputs` authenticates the complete original selection and returns immutable `CheckedLatticeOutputs`: borrowed exact ordered Integer handles and selection evidence, the exact Real column `r = q − B·k`, and an independently replayable checked identity `q = B·k + r`. It retains original target, basis, offset, context and range identity from (`rule:cas:lattice-tuple-identity`). Exact literal embeddings of the checked Integers require no machine conversion; the existing matrix equality checker discharges the reconstruction before publication (`test:integration:lattice-exact-outputs`). For translated lattices r retains φ, lying in `φ + B·[0,1)^d`; φ is not subtracted twice. Output construction is atomic, and a borrowed complete question/enclosure view is available separately through `Cas::lattice_selection_evidence` (`test:integration:lattice-output-evidence-work`).

**Rule (Separate coordinate representation and capacity)** · `rule:cas:lattice-coordinate-capacity`

`Cas::materialize_lattice_count` checks one selected coordinate against nonnegative `u64` representation and inclusive capacity; `Cas::materialize_lattice_index` checks signed `i64` representation and an inclusive interval. Negative counts, oversized exact Integers and capacity overflow return typed `DecisionMaterializationCapacity` while retaining the exact tuple and its proof bytes (`test:integration:lattice-output-capacity`), (`test:integration:lattice-output-signed-capacity`). Missing coordinates, reversed intervals, foreign stores and nonselection roots refuse at their owning checks (`test:integration:lattice-output-refusals`). These consumers follow (`rule:cas:lattice-exact-outputs`) without rounding, wrapping or clamping; physical kind, aggregate allocation and live attachment remain separate concerns under (`req:cas:lattice-tuple-results`).

**Example (Exact representative and capacity fixtures)** · `ex:cas:lattice-output-fixtures`

The narrow torus returns `(20−6π,10−2π)`, phase wrap returns `π/2`, the separately certified owned wrap face returns zero, scalar LC returns `10/Pi−3`, and the grid returns `(1/20,1/80)`. Shifting that grid by `φ = (1/10,1/20)` selects `(1,2)` and returns `(7/40,3/40)`, with fresh reconstruction replay (`test:integration:lattice-exact-outputs`). Grid capacity 1 refuses its first selected coordinate 2; negative −3 remains a valid signed index, and exact `18446744073709551616` retains its descriptor and reconstruction despite exceeding machine representations (`test:integration:lattice-output-capacity`), (`test:integration:lattice-output-signed-capacity`). These exercise the exact/capacity separation of (`rule:cas:lattice-coordinate-capacity`).

**Example (Exact output and conversion resource boundaries)** · `ex:cas:lattice-output-costs`

After selection, output construction/fresh identity inspection cost 12,916/1,426 Work for narrow torus, 6,737/1,255 for phase wrap, 6,880/1,208 for scalar LC and 12,916/1,389 for grid; their identity witnesses contain 1,426, 1,255, 1,208 and 1,389 bytes respectively. These are additional output-owner costs, separate from (`ex:cas:lattice-tuple-costs`), with literal atomic `N`/`N−1` Work boundaries including 37 prior Work (`test:integration:lattice-output-work`). Returned output allowance has an atomic identity-length-plus-512 byte boundary (`test:integration:lattice-output-storage`). Borrowed evidence costs 4 Work, unsigned conversion 38 and signed conversion 37, each with literal boundaries and unchanged caller limits (`test:integration:lattice-output-evidence-work`), (`test:integration:lattice-output-conversion-work`). Translated, owned-face, negative and beyond-`u64` outputs have exact-value coverage under (`ex:cas:lattice-output-fixtures`), without separate measured cost pins.

**Example (Kernel-origin refusal baseline)** · `ex:cas:kernel-origin-baseline`

The measured seed's payload-free `ScalarKernel` refused before replay or an additional Work charge. The scoped scalar payload now charges four identity units before refusing an empty trace as `Invalid(UnsupportedCertificate)` at `scalar kernel coverage`: 17 prior Work becomes 21 while every graph record remains unchanged (`test:integration:kernel-origin-baseline`). The added charge authenticates the new certificate's explicit target, context and family. `MatrixKernel` and provenance-only claims retain the original unsupported boundary (`test:integration:decision-enclosure-unsupported-origins`), and successful exact rational and Machin routes retain their independent costs (`ex:cas:decision-enclosure-examples`).

**Requirement (Receiving the scalar certificate record)** · `req:cas:scalar-kernel-record-checker`

The closed rational-leaf subset of the root decision design's certificate-origin requirement is implemented by (`rule:cas:scalar-kernel-certificate`), with exact endpoint relations, original scope matching and retained wire replay. Version-two closed native input sets additionally admit rational multiples of pi with independently replayed Machin evidence under (`rule:cas:scalar-kernel-native-inputs`). Version-three explicit physical source boxes are checked under (`rule:cas:scalar-kernel-family-inputs`). Version-four scalar affine definitions are checked under (`rule:cas:scalar-kernel-affine-inputs`). Statistical readings, general recipes and matrix-kernel certificates remain open. A scalar record alone grants no source or physical interpretation beyond the original target and explicit assumptions checked by (`rule:cas:decision-enclosure-authority`), (`rule:cas:scalar-kernel-family-inputs`), and `MatrixKernel` remains unsupported (`rule:cas:decision-enclosure-refusals`).

**Rule (Scoped scalar kernel certificate checking)** · `rule:cas:scalar-kernel-certificate`

`EnclosureOrigin::ScalarKernel` carries a versioned `ScalarKernelCertificate` binding the original expression, context and admitted family to a nonempty ordered record inventory. Version 1 has exact rational leaves, sums, products, reciprocals and positive square roots; every operand reference must point backwards. The checker replays all inclusive rational endpoint relations over the complete earlier operand boxes, proves reciprocal/root domains and independently reconstructs exact meaning through the closed constant normalizer before matching the complete original target (`test:integration:decision-kernel-closed-oracles`), (`test:integration:decision-kernel-full-box-relations`). Inward endpoints, zero divisors and forward references refuse at `scalar kernel endpoint relations`; changed scope, a false original target and a nominal point offered as coverage for a varying input refuse at `scalar kernel coverage` (`test:integration:decision-kernel-endpoint-forgeries`), (`test:integration:decision-kernel-target-forgery`), (`test:integration:decision-kernel-nominal-coverage-refuses`). All original operands are inspected, all refusals are atomic, and spent Work remains spent.

**Rule (Additive scalar origin wire grammar)** · `rule:cas:scalar-kernel-wire`

The scalar payload uses additive enclosure-origin tag 5 with semantic version 1 for the original rational-leaf grammar, version 2 for (`rule:cas:scalar-kernel-native-inputs`), version 3 for (`rule:cas:scalar-kernel-family-inputs`) and version 4 for (`rule:cas:scalar-kernel-affine-inputs`); the old payload-free tag 1 refuses as `UnsupportedVersion`. Exact rational, Machin, unsupported matrix and provenance tags retain their existing bytes. The complete scalar original scope, ordered laws and rational intervals survive certified membership export and independent replay in a fresh CAS store, including every retained source assumption (`test:integration:decision-kernel-membership-wire`). This extends the prerequisite route of (`rule:cas:scalar-kernel-certificate`) without changing existing decision schema versions or granting an unchecked record proof authority.

**Rule (Reusing the checked original square root)** · `rule:cas:scalar-kernel-root-reuse`

The final positive-root record of (`rule:cas:scalar-kernel-certificate`) may derive equality from the already checked original: its normalized strict-real half-power must have the identical rational radicand and exponent `1/2`, or its nonnegative rational value must square to that radicand. Every original operand is checked before this reuse, and both squared endpoint relations are independently replayed. Intermediate roots and unmatched shapes retain full reconstruction; wrong signs and different radicands refuse at coverage (`test:integration:decision-kernel-root-reuse-boundary`). No source assumption, input interval or numerical result supplies this equality.

**Example (Complete scalar certificate receipt costs)** · `ex:cas:scalar-kernel-receipt-costs`

The constant `1/10`, reciprocal `1/3` and positive `sqrt(2)` fixtures cost 10,224, 23,001 and 69,137 Work including 17 prior caller Work, retain 1,320/1,720/1,720 output bytes and carry 1/2/2 ordered law records respectively. Literal `N`/`N−1` checks pin success and atomic refusal at the final receipt copy, unchanged limits, unchanged graph counts and spent Work (`test:integration:decision-kernel-work-boundaries`). Before (`rule:cas:scalar-kernel-root-reuse`), the root cost 124,827 Work; reuse saves 55,756 with identical output ownership. Independent component pins measure 57,717 for original-root admission, 56,587 for the avoided reconstruction and 2,176 for the squared endpoint comparisons (`test:integration:decision-kernel-root-cost-components`). The constant and reciprocal costs do not change, and all existing exact rational and Machin pins remain those of (`ex:cas:decision-enclosure-examples`).

**Rule (Closed native input coverage and Machin leaves)** · `rule:cas:scalar-kernel-native-inputs`

Scalar certificate version 2 adds a closed input law carrying an exact center, nonnegative total radius and a rational or rational-times-pi nominal source. The checker independently proves that the entire exact set `[center−radius,center+radius]` fits the recorded interval, then proves containment of the nominal source; pi multiples retain their complete finite Machin argument and either check it or cite the identical store-local judgment under (`rule:cas:pi-machin-certificates`), (`def:cas:pi-bound-cache`). The input's exact meaning is its checked coherent source, never its center. Truncating a nonzero input set to a nominal singleton refuses at `scalar kernel input coverage`, as shown in the root decision design’s original live LC scalar certificate trace. The original target/context/family checks and complete-box arithmetic remain those of (`rule:cas:scalar-kernel-certificate`). These data grant no physical or live identity by themselves; shared Machin judgments retain the complete key of (`rule:cas:pi-bound-cache-key`).

**Rule (Retained scalar Machin dependency)** · `rule:cas:scalar-kernel-machin-citation`

A version-two input's Machin theorem survives Integer selection export, fresh-store inspection and citation traversal alongside the original source hypothesis, as exercised by the root decision design’s Original live LC scalar certificate trace. Existing version-one law tags and every exact-rational/Machin origin encoding retain their bytes under (`rule:cas:scalar-kernel-wire`); version one refuses the new input law and unknown semantic versions refuse before replay. Version two still refuses varying originals (`test:integration:decision-kernel-nominal-coverage-refuses`); explicit source-box premises require version three under (`rule:cas:scalar-kernel-family-inputs`).

**Requirement (Checked scalar record reconstruction reuse)** · `req:cas:scalar-kernel-record-reuse`

The exact records of (`rule:cas:scalar-kernel-native-inputs`) are retained after one successful reconstruction under (`def:cas:scalar-record-cache`). Reusing the identical checked inventory avoids another reconstruction; full endpoint relations and original-target admission remain independent under (`rule:cas:scalar-kernel-certificate`). The identical live Machin certificate costs 73 Work to cite under (`def:cas:pi-bound-cache`), (`test:unit:machin-cache-dyadic-citation`), while retaining (`rule:cas:scalar-kernel-machin-citation`).

**Definition (Store-local checked scalar records)** · `def:cas:scalar-record-cache`

A successful scalar receipt retains the independently reconstructed exact meaning of every ordered record as one anonymous graph lemma under (`thm:cas:scalar-checked-record-inventory`), (`rule:cas:scalar-graph-publication`). The structural index owns only canonical keys and node identifiers; the old retained-result side table is removed. Later validation of the identical complete inventory borrows those checked meanings while independently replaying all original-target, scope, native-set and endpoint obligations (`rule:cas:scalar-kernel-certificate`), (`test:unit:scalar-record-cache-reuses-meanings`). No retained record is a portable witness or a new source hypothesis; fresh-store inspection reconstructs its own meanings under (`rule:cas:scalar-kernel-wire`).

**Rule (Complete scalar record retention keys)** · `rule:cas:scalar-record-cache-key`

The key uses the existing complete canonical certificate encoding, including semantic version, original expression, context, input family, ordered laws, all native sources, every endpoint and every earlier-record reference. Local graph references are interpreted only under the same strong store identity and rollback generation, following (`rule:cas:constant-cache-key`). Equal printed signs and component widths cannot identify different rational contents: changing an input from `2/5` to `3/5` misses retention and refuses at original-target matching (`test:unit:scalar-record-cache-content-forgery`). A fresh store or rollback reconstructs independently, and a saturated generation disables retention (`test:unit:scalar-record-cache-owner-and-rollback`).

**Rule (Scalar record retention accounting)** · `rule:cas:scalar-record-cache-accounting`

Complete key encoding and byte comparison spend within the existing conservative record-copy allowance. The kind-specific ordered index charges key length times the bit width of its retained inventory count; a transient attempt prepays each unpublished inventory comparison. Each citing ledger reserves complete retained keys, exact graphs and registration metadata beside subsequent scratch; insertion also checks source-store payload, vertex and edge ceilings. A failed receipt copy discards the staged suffix without refunding spent Work, while graph rollback invalidates earlier nodes' reusable generations while discarded logical references stay absent (`rule:cas:scalar-record-cache-key`), (`test:unit:scalar-record-cache-owner-and-rollback`), (`test:unit:scalar-record-cache-work-boundaries`). Cold receipt Work and every returned witness byte remain those of (`ex:cas:scalar-kernel-receipt-costs`), (`rule:cas:scalar-kernel-wire`).

**Example (Checked scalar lookup and lifecycle costs)** · `ex:cas:scalar-record-cache-costs`

For the original reciprocal of `2/5`, a cold receipt costs 22,600 Work and a warm receipt 22,051; both return 1,720 logical bytes. Cold success adds one scalar lemma and four edges, while warm reuse preserves the complete canonical graph snapshot (`test:unit:scalar-record-cache-reuses-meanings`). The complete 104-byte key costs 104 Work to compare against one retained inventory; lookup and complete cold/warm receipts have literal `N`/`N−1` boundaries with 17 prior Work (`test:unit:scalar-record-cache-lookup-work`), (`test:unit:scalar-record-cache-work-boundaries`). Retention owns 1,424 bytes, with 64 additional ledger-registration bytes; one caller-retained byte gives a 1,489/1,488 storage boundary (`test:unit:scalar-record-cache-storage-boundaries`). Concurrent callers retain one reconstruction while preserving the store's thread traits (`test:unit:scalar-record-cache-concurrent-store`), (`rule:cas:scalar-record-cache-key`).

**Definition (Store-local checked Machin bounds)** · `def:cas:pi-bound-cache`

`PiBound` enclosures and scalar Pi-carrying input records retain one anonymous graph lemma for each complete successfully checked Machin certificate under (`rule:cas:pi-graph-publication`). Later uses cite that identical finite theorem while retaining every original-expression admission, scope check, interval reduction and containment obligation (`rule:cas:decision-enclosure-replay`), (`rule:cas:scalar-kernel-native-inputs`). First use runs the unchanged checker of (`rule:cas:pi-machin-certificates`); standalone `PiBoundCertificate::check` remains independent (`test:unit:machin-cache-reuses-certificate`).

**Rule (Graph-owned finite Machin judgments)** · `rule:cas:pi-graph-publication`

An `AnonymousLemma` Machin node instantiates the registered `constant.pi-machin-bounds@1` schema of (`thm:cas:constant-pi-machin-bounds`) with its complete finite expansion, exact sums and outward bounds. Its first original consumer has an authenticated incoming `CheckedEvidence` edge to the node, and the node records that original dependency; the theorem itself has no context assumption and later original consumers still perform their independent scope and target checks under (`rule:cas:decision-enclosure-replay`). Only the complete finite checker can stage the node. One successful cold citation adds one vertex, two edges and 936 logical payload bytes for the 70-byte fixture; warm reuse preserves canonical graph bytes (`test:unit:machin-cache-reuses-certificate`). A missing evidence edge refuses at `checked Machin certificate`, and a late enclosing refusal publishes no node while retaining all 17,572 checking Work (`test:unit:machin-graph-evidence-authentication`), (`test:unit:machin-graph-enclosing-refusal`). All scalar and Machin nodes in an attempt pass combined publication preflight before either kind is admitted under (`rule:cas:scalar-graph-publication`).

**Rule (Complete Machin retention keys)** · `rule:cas:pi-bound-cache-key`

The key contains every canonical byte of the theorem revision, both term counts, both exact partial sums and both declared bounds. Allocation-free byte iterators over the owned canonical fields agree with the existing encoder for zero, sign and multiple magnitude limbs (`test:unit:machin-cache-canonical-byte-view`). Different digits with the same printed sign and component widths miss retention; mutations of revision, counts, either sum or either bound refuse at the finite Machin checker (`test:unit:machin-cache-forged-fields`). Strong store identity and rollback generation qualify reuse, and saturation disables hits (`test:unit:machin-cache-owner-and-rollback`), following (`rule:cas:constant-cache-key`).

**Rule (Machin citation accounting and refusal)** · `rule:cas:pi-bound-cache-accounting`

The kind-specific ordered index prepays complete requested key length plus one, including an empty index; unpublished entries in the enclosing attempt have separately prepaid complete comparisons. The graph node and structural key share one immutable allocation of canonical certificate fields, so warm probes allocate no encoding buffer. The ordinary full-validation allowance covers cold staging and publication; graph rollback requires full independent checking before a stale namespace is indexed for reuse under (`rule:cas:pi-bound-cache-key`). Scalar and Machin nodes contribute to the same graph payload total and caller registration account, while an enclosing refusal discards the complete staged suffix and speculative capacity without refunding Work (`test:unit:machin-cache-late-refusal`), (`test:unit:machin-cache-refusal-releases-growth`), (`test:unit:machin-graph-enclosing-refusal`), (`rule:cas:scalar-record-cache-accounting`). Rational-only origins add no Machin judgment under (`rule:cas:decision-enclosure-replay`).

**Example (Checked Machin citation costs)** · `ex:cas:pi-bound-cache-costs`

The LC two/one-term certificate costs 17,576 Work for its first in-place validation and 72 for an identical citation, retaining 936 bytes plus 64 ledger-registration bytes. One additional caller byte gives a literal 1,001/1,000 storage boundary (`test:unit:machin-cache-reuses-certificate`), (`test:unit:machin-cache-storage-boundaries`). The live LC certificate's distinct dyadic endpoints use a 73-byte key: first validation costs 18,099 Work and citation 75, retaining the original 692-byte certificate ownership (`test:unit:machin-cache-dyadic-citation`). Cold and warm `N`/`N−1` tests retain 17 prior Work and publish no failed judgment (`test:unit:machin-cache-work-boundaries`), (`rule:cas:pi-bound-cache-accounting`).

## Rational endpoint enclosures · `sec:cas:rational-enclosures`

**Definition (Validated interval arithmetic)** · `def:cas:enclosure-intervals`

`enclosure::Interval` owns canonical ordered rational endpoints. Its constructor refuses reversal; addition, subtraction, multiplication, reciprocal, absolute value and maximum compute exact endpoint relations and round outward to a declared dyadic grid. Signed floor and ceiling preserve negative endpoints and exact grid points. A reciprocal refuses every zero-containing interval. Intersection requires compatible subject and premises from its caller and refuses an empty result; an interval by itself asserts neither an expression's range nor a context hypothesis. Component, intermediate, exponent and Work ceilings apply before arithmetic, including grid construction (`test:unit:enclosure-grid-integer-oracle`), (`test:unit:enclosure-arithmetic-extrema-oracle`), (`test:unit:enclosure-interval-refusals`).

**Definition (Original enclosure requests and reports)** · `def:cas:enclosure-requests`

`EnclosureRequest` names the original target and context, an ordered box of distinct free coordinates, and a width, at-most, strict-less-than or equality goal. The box restricts the queried domain; it supplies no global hypothesis. Version-one `RefinementPolicy` declares absolute precision, grid and round ceilings, analytic term and binary-reduction ceilings and Work reserved for independent checking. Supported grammar metadata is derived at expression admission so unsupported original families and impossible initial schedules refuse before evaluation Work. Original operands still undergo independent domain checking, including a divisor hidden by multiplication by zero. The current grammar is rational literals, free real, rational or integer coordinates, negation, ordered addition, subtraction, multiplication and division, and strict-real half powers with a literal exponent; two nested half powers express a fourth root under (`rule:cas:enclosure-root-grid`). The closed `NaturalLog` operator adds positive real logarithms under (`rule:cas:enclosure-log-atanh`); an opaque call name grants no logarithm semantics. The closed `Exponential` operator adds real exponentials under (`rule:cas:enclosure-exp-taylor`). The closed `Sigmoid` operator adds the logistic composition under (`rule:cas:enclosure-sigmoid-compose`), and `Tanh` adds the hyperbolic composition under (`rule:cas:enclosure-tanh-compose`). The closed `PositivePower` operator adds strictly positive bases with bounded literal rational exponents under (`rule:cas:enclosure-positive-power`). The remaining analytic families remain unsupported (`test:unit:enclosure-zero-work-preflight`), (`test:unit:enclosure-original-domain-refusals`).

**Rule (Checked decisions and stopping)** · `rule:cas:enclosure-outcomes`

`CheckedEnclosure::retained_bytes` reports the existing CAS `enclosure::footprint` size of the returned checked receipt as data, not inclusion evidence; carrying it adds no traversal or Work charge.

`Cas::enclose` and `Cas::check_enclosure` require mutable CAS access. Proved and Refuted describe a completely checked predicate or its negation; overlapping bounds are Undecided with Straddle, never equality. Width-only success returns Bound without a predicate verdict. `WidthLimit` and `WorkExhausted` preserve an earlier checked bound; exhaustion before one returns Exhausted without evidence. Cooperative interruption is observed at charged boundaries and returns Interrupted without a verdict. Invalid certificates refuse. Reports retain the achieved precision, completed rounds, consumed Work, cumulative ledger and the exact resource fault when a ceiling stops evaluation. A caller with only shared CAS access cannot invoke either entry point; there is no side-table evaluation route (`test:unit:enclosure-honest-outcomes`), (`test:unit:enclosure-interruption-rollback`).

**Theorem (Rational enclosure inclusion)** · `thm:cas:enclosure-rational-inclusion`

Formal schema `enclosure.rational-inclusion`, version 1. The original rational expression lies in the checked interval throughout its ordered box under its original context. Required premises: Original `DomainGuard`, exact `Equality` and endpoint `Enclosure` relations, with `NonZero` for each divisor; all operands are checked before any simplification. Standing: Lemma; instances are CAS-checked.

**Rule (Closed rational enclosure checker)** · `rule:cas:enclosure-checker`

`ENCLOSURE_SCHEMAS` and the exhaustive `EnclosureLaw` dispatcher register the working rational inclusion, root-grid, log-atanh, exp-taylor, sigmoid-compose, tanh-compose and positive-power checkers. A root-bearing transcript identifies the root schema, and `CheckedEnclosure::formal_schemas` also names the rational inclusion schema for its operand steps; the receiver derives this inventory from the original expression. The original dependency closure and each child-before-parent endpoint relation are checked independently of the producer; ordered operand references and formal premise kinds are reconstructed from that original schedule, never accepted as caller Boolean flags. A logarithm transcript names its analytic schema and rational operand law, adding the root schema only when replay encounters a root. An exponential transcript adds its analytic law and only the root and logarithm laws actually used by its operands. The next analytic family needs its own implemented checker and schema before it can become supported (`test:unit:enclosure-fresh-store-replay`), (`test:unit:enclosure-certificate-mutations`).

**Assumption (Enclosure premise shape)** · `assum:cas:hyp-enclosure`

Formal hypothesis `enclosure.hyp.enclosure`, version 1. The original subject lies between the ordered rational endpoints throughout the exact coordinate box. Required premises: Original subject, context, ordered coordinate box and endpoints; an unchecked interval confers no hypothesis authority. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Half-Pi witness)** · `assum:cas:hyp-half-pi-witness`

Formal hypothesis `hyp.half-pi-witness`, version 1. The original Real operand equals Pi times half its retained concrete integer. Required premises: Exact original operand, canonical integer, context and domain; a retained statement alone supplies no recognition authority. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Formal-series evidence)** · `assum:cas:hyp-series-evidence`

Formal hypothesis `hyp.series-evidence`, version 1. The exact finite object computation, including zero-constant composition powers and accumulations, source congruence or complete polynomial seed holds at its recorded order. Required premises: Original metadata and domains; exact zero witness and ordered composition restrictions; closed ordered source/object/ordinary-domain premise vectors for lifted inference, polynomial seeds and the three admitted origin laws; classification supplies no proof. Standing: Hypothesis; every undischarged use remains conditional.

**Assumption (Integer evidence)** · `assum:cas:hyp-integer-evidence`

Formal hypothesis `hyp.integer-evidence`, version 1. The exact ordered Integer family premise sequence has the mode-dependent checked shape. Required premises: The registered native checker checks each ordered proof source, frame, guard and arithmetic role; this classification supplies no proof. Standing: Hypothesis; every undischarged use remains conditional.

**Example (Rational enclosure resource pins)** · `ex:cas:enclosure-resource-pins`

For the original product (−2/3)·(7/5) at precision 4, working grid 12 and presentation grid 6, cold evaluation costs 74,811 Work and warm evaluation costs 16,221. Generation with an already encoded original scope costs 16,169, independent transcript checking costs 37,516, and publication of the checked receipt with its already encoded key costs 2,964; each has a literal N/N−1 control, with seven prior Work also retained for the three isolated phases. The portable witness occupies 617 bytes and the retained receipt plus key occupies 2,964 bytes, with separate witness, output and staged refusal boundaries. Rounding 1/3 to grid 4 needs component bits 5 and intermediate bits 6; with intermediate ceiling 64 the conservative scratch reservation is 1,536 bytes. These are measured contracts of the stated fixtures, not raised defaults (`test:unit:enclosure-cold-warm-work`), (`test:unit:enclosure-phase-work-pins`), (`test:unit:enclosure-byte-pins`), (`test:unit:enclosure-grid-size-pins`).

**Rule (Enclosure retention and replay)** · `rule:cas:enclosure-retention`

Checked enclosures are typed anonymous-judgment payloads in the source graph, with checked-evidence edges, complete original scope, certificate bytes and presentation grid in their keys. They use the existing owner, rollback generation and transaction journal. A complete round reserves its output, independently checks its receipt and finishes its fallible result copying before staging. Enclosures join scalar inventories and Machin bounds in the same `PendingJudgment` suffix: combined preflight precedes every graph edit or namespace refresh, and publication has no fallible suffix under (`rule:cas:scalar-graph-publication`), (`rule:cas:pi-graph-publication`). Enclosure entry points retain exclusive mutable access; clients with shared owners use the owner’s fallible exclusive guard. Refusal discards the staged suffix and removes speculative nodes and edges without refunding Work or discarding earlier committed evidence. Retained lookup, copying, containment, checking and publication are metered. Warm requests can finish within an allowance that cold work exhausts, with the difference reported explicitly. The portable `NRZENCW1` certificate carries the selected schema and version, complete canonical scope, grids and finite endpoint records; receiving-store checking reconstructs the expected source closure instead of trusting runtime identities (`test:unit:enclosure-staged-publication`), (`test:unit:enclosure-cold-warm-work`), (`test:unit:enclosure-fresh-store-replay`).

**Theorem (Nonnegative root grid)** · `thm:cas:enclosure-root-grid`

Formal schema `enclosure.root-grid`, version 1. The nonnegative square root lies between the checked dyadic endpoints; nested instances enclose fourth roots and rational operand steps retain their own inclusion law. Required premises: Original `DomainGuard`, `NonNegative` radicand, `IntegerRange` for the grid, exact `Equality` for scaling and operand `Enclosure`; every rational operand step is independently checked. Standing: Lemma; instances are CAS-checked.

**Rule (Root grid production and independent replay)** · `rule:cas:enclosure-root-grid`

For nonnegative `n/d` and working grid `q`, the bounded integer bit-trial root proposes `k = floor(sqrt(floor(n*2^(2q)/d)))`. Replay calls no root finder: it checks nonnegative grid endpoints and exact squared inequalities equivalent to `k²*d ≤ n*2^(2q) < (k+1)²*d`. An exact grid root is a singleton; otherwise the endpoints are `k/2^q` and `(k+1)/2^q`. Zero is explicit, a negative lower radicand refuses, and monotonicity applies the law to both input endpoints. A fourth root consists of two checked square-root nodes, preserving both finite records. The existing strictly positive exact-constant and scalar-kernel root laws retain their domains and costs; this numerical schema adds no positivity authority (`test:unit:enclosure-root-integer-oracle`), (`test:unit:enclosure-root-grid-boundaries`), (`test:unit:enclosure-fourth-root-containment`), (`test:unit:enclosure-root-refusals`).

**Rule (Root refinement and refusal)** · `rule:cas:enclosure-root-refinement`

Root requests use the existing original-scope policy, outward presentation grid and compatible-round intersection. Preflight checks the doubled grid exponent before spending Work; the producer checks scaled-integer size before shifting. Independent replay binds the schema, radicand, exponent, original context and both grids. It reads the exponent operand itself and requires the rational one-half, even if admission metadata says the shape is supported (`test:unit:enclosure-root-exponent-independent`). An interval spanning a threshold remains `Straddle`, a completed insufficient width remains `WidthLimit`, and interruption at a charged boundary publishes no mathematical verdict or anonymous judgment. No negative-domain or resource refusal changes prior graph evidence (`test:unit:enclosure-root-mutations`), (`test:unit:enclosure-root-refinement`), (`test:unit:enclosure-root-interruption`), (`test:unit:enclosure-root-size-pins`).

**Example (Root resource pins)** · `ex:cas:enclosure-root-resource-pins`

For the radicand 2 at working grid 12, grid production costs 1,696 Work and independent squared-endpoint replay costs 10,368. At requested precision 4 and presentation grid 6, complete square-root evaluation costs 60,207 Work cold and 16,237 warm; the nested fourth root costs 86,045 cold and 18,526 warm. Each figure has a literal N/N−1 control, and every exhausted cold or warm request leaves graph bytes unchanged. The square-root witness is 607 bytes; its checked receipt plus key is 2,945 bytes, with independent witness, output and staged N/N−1 controls. Grid production requires integer exponent 24, component bits 13, intermediate bits 26 and staged scratch 384 bytes, each paired with its one-less refusal. These new fixture pins leave (`ex:cas:enclosure-resource-pins`) and the strict-positive root pins unchanged (`test:unit:enclosure-root-work-pins`), (`test:unit:enclosure-root-size-pins`).

**Theorem (Finite logarithm enclosure)** · `thm:cas:enclosure-log-atanh`

Formal schema `enclosure.log-atanh`, version 1. The positive target reduced as x=2^k*m is enclosed by finite atanh sums and geometric tails, including the one-third instance for log two. The law includes the analytic identity, convergence, monotonicity and tail inequality; finite tests do not prove those analytic premises. Required premises: Original `DomainGuard`, `StrictSign` for the argument, exact `Equality` for reduction, `IntegerRange` for the exponent and term count, and `Enclosure` for reconstructed partial sums and log two. Standing: Lemma; instances are CAS-checked.

**Rule (Logarithm production and independent replay)** · `rule:cas:enclosure-log-atanh`

For positive x, the producer reduces x=2^k*m with 1≤m<2 and u=(m−1)/(m+1), sums N odd terms 2*u^(2*j+1)/(2*j+1) for 0≤j<N, and bounds the omitted tail by 2*u^(2*N+1)/((2*N+1)*(1−u²)). Each multiplication, division and accumulation is outward rounded on the working dyadic grid, so the recorded sum and tail include arithmetic error. Log two uses u=1/3; a signed interval product combines k*log(2)+log(m), and an ordinary exact factor-two product expresses twice log two. Monotonicity applies to both positive input endpoints. Replay independently reconstructs the reduction equality, reduced argument, recurrence and tail using exact endpoint relations; it calls neither the producer nor its series traversal. Equal singleton endpoint evidence is compared and copied with charged Work. Within one replay, identical log-two recurrence evidence cites the already checked bound; complete recurrence comparison is charged, while each original reduction and signed combination still checks independently (`test:unit:enclosure-log-shared-two`). Exact log one is zero (`test:unit:enclosure-log-integral-oracle`), (`test:unit:enclosure-log-mutations`), (`test:unit:enclosure-log-retention`).

**Rule (Logarithm sizing and domain boundaries)** · `rule:cas:enclosure-log-sizing`

From requested precision p and a conservative reduction bound K, integer sizing chooses t=p+4+ceil(log2(K+1)), N=max(1,ceil(t/3)) and q=t+4+ceil(log2(N+1)). Literal operands supply a component-bit bound on K; other operands use the declared reduction ceiling. Overflow or an initial schedule beyond the policy or resource ceilings refuses before evaluation Work. Sizing chooses work, not evidence: only checked tails justify a returned bound. A missed width doubles the term count and guard precision within the original ceilings. A directly nonpositive input domain refuses; a computed boundary not yet separated from zero requests refinement and reports `DomainBoundary` without a mathematical verdict if separation is not obtained. A threshold straddle remains undecided, and interruption never publishes a partial judgment (`test:unit:enclosure-log-sizing`), (`test:unit:enclosure-log-domains`), (`test:unit:enclosure-log-interruption`).

**Rule (Logarithm retention and controls)** · `rule:cas:enclosure-log-evidence`

Logarithm certificates append finite endpoint reductions and series records under their own registered family, preserving the prior rational and root encodings. Log two and twice log two retain checked original-scope judgments through the same anonymous-lemma mechanism as other enclosures, with no side cache. Reuse still checks the request's analytic ceilings and reports its charged Work. The oracle bounds the integral of 1/x by independent integer rectangle sums; it shares neither series code nor reduction code. Changed tails, term counts, reductions, reduced arguments and source joins refuse before publication, and a receiving store replays the portable evidence independently (`test:unit:enclosure-log-integral-oracle`), (`test:unit:enclosure-log-mutations`), (`test:unit:enclosure-log-retention`).

**Example (Logarithm resource pins)** · `ex:cas:enclosure-log-resource-pins`

For log two at requested precision 4, the conservative first schedule uses four terms and working grid 17, with presentation grid 6. Complete evaluation costs 627,892 Work cold and 16,830 warm; independent fresh-store replay costs 330,443. Each has a literal N/N−1 control with unchanged graph bytes on exhaustion. The witness is 918 bytes and the checked receipt plus retention key is 5,666 bytes, each with its one-less refusal. Initial term ceilings 4/3 and grid ceilings 17/16 distinguish supported evaluation from zero-Work preflight refusal. The two-node transcript `log(2)+log(4)` costs 378,979 Work for independent replay with shared log-two evidence; its 378,979/378,978 control retains seven prior Work and refuses recurrence rebuilding (`test:unit:enclosure-log-shared-two`). The rational and root pins are unchanged (`test:unit:enclosure-log-work-pins`), (`test:unit:enclosure-log-size-pins`).

**Theorem (Finite exponential enclosure)** · `thm:cas:enclosure-exp-taylor`

Formal schema `enclosure.exp-taylor`, version 1. The real exponential lies in the checked Taylor-tail enclosure after exact binary reduction, interval squarings and negative-argument reciprocal. The analytic series, addition law and monotonicity belong to this law; finite samples do not prove them. Required premises: Original `DomainGuard`, exact reduction `Equality`, `NonNegative` reduced argument, `IntegerRange` for reduction and degree, `StrictSign` for the tail denominator, and `Enclosure` for every recurrence and reconstruction. Standing: Lemma; instances are CAS-checked.

**Rule (Exponential production and independent replay)** · `rule:cas:enclosure-exp-taylor`

For a nonnegative magnitude, reduction selects the least binary count `k` making `a = abs(x)/2^k` at most one half. The producer encloses the ascending Taylor sum through degree `N` and its first omitted term, then divides that term by `1-a/(N+2)` to enclose the positive remainder. Every recurrence operation rounds outward, so arithmetic error remains in the bound. The checker independently authenticates the original reduction, its minimal count, every finite recurrence summary and the positive tail denominator; it performs the actual `k` interval squarings and the reciprocal for a negative original endpoint. Exact zero has a separately checked singleton result of one. Monotonicity joins both endpoints, and no successful result bypasses replay (`test:unit:enclosure-exp-product-oracle`), (`test:unit:enclosure-exp-corruptions`).

**Rule (Exponential sizing and bounded reconstruction)** · `rule:cas:enclosure-exp-sizing`

Resident component-bit metadata supplies a conservative reduction ceiling `K`; unknown composite arguments use the declared ceiling. Fixed-width preflight computes `M=2^K`, `t=p+4+K+M`, and `F(m)=sum(floor(log2(j)))` for integers `j` from one through `m`. A bounded binary search selects the least `m>=2` satisfying `m+F(m)>=t+1`, using the universal reduced-argument bound with `s=1`; the degree is `m-1` and working grid is `t+4+ceil(log2(m+K+1))`. Composite families share the maximum working grid and retain their own degree schedules. Overflow or an impossible initial schedule refuses with zero Work. These computations choose cost, never prove an enclosure: checked finite tails and reconstructed width supply the evidence. Only a width miss permits doubling within the unchanged ceilings. Component and intermediate limits bound output growth, and a negative reciprocal never silently underflows (`test:unit:enclosure-exp-sizing`), (`test:unit:enclosure-exp-interruption`).

**Rule (Exponential evidence and controls)** · `rule:cas:enclosure-exp-evidence`

`ExpSeries`, `ExpEndpoint` and `ExpEvidence` retain the finite sum, first omitted term, tail, reduced argument and squaring count at each original endpoint. Their schema-specific encoding leaves earlier family encodings unchanged; every decoded interval passes its constructor. Checked results enter the same transactional anonymous-lemma publication path as other enclosures. Fresh-store checking reconstructs all endpoint relations, retained hits charge their actual work, and interruption leaves no speculative judgment. Independent exact product bounds use `(1+x/n)^n` and `(1-x/n)^(-n)` for positive `x<n`, with reciprocal bounds for negative arguments, sharing no Taylor recurrence. Corrupt reductions, degrees, tails, source joins and endpoints refuse (`test:unit:enclosure-exp-product-oracle`), (`test:unit:enclosure-exp-corruptions`), (`test:unit:enclosure-exp-work-pins`).

**Example (Exponential resource pins)** · `ex:cas:enclosure-exp-resource-pins`

For the exponential of one half at requested precision 4, the initial degree is 5, working grid 18 and presentation grid 6. Complete cold evaluation costs 586,713 Work, a retained hit costs 15,678 and fresh-store replay costs 312,019. With scope already encoded, generation costs 265,427 and independent transcript checking costs 298,692. Each Work figure has a literal N/N−1 control with seven prior Work retained; exhaustion publishes no speculative judgment. Isolated publication with an already encoded key costs 4,338 Work and has the same cumulative one-less control. The witness is 771 bytes and the checked receipt plus retention key is 4,335 bytes, with separate witness, output and staged one-less refusals. The isolated recurrence needs component bits 37 and intermediate bits 38, each with its one-less refusal (`test:unit:enclosure-exp-arithmetic-size-pins`). Degree ceilings 5/4 and grid ceilings 18/17 distinguish evaluation from zero-Work preflight refusal. Existing rational, root and singleton log-two pins remain unchanged; repeated identical log-two evidence within a transcript now avoids recurrence reconstruction and still charges comparison (`test:unit:enclosure-exp-work-pins`), (`test:unit:enclosure-exp-phase-pins`), (`test:unit:enclosure-exp-size-pins`), (`test:unit:enclosure-log-shared-two`).

**Theorem (Logistic sigmoid enclosure)** · `thm:cas:enclosure-sigmoid-compose`

Formal schema `enclosure.sigmoid-compose`, version 1. The logistic sigmoid is enclosed by its sign-selected exponential quotient, exact half at zero, monotone endpoints and intersection with its proved range. Symmetry and range are analytic identities, not empirical clamps. Required premises: Original `DomainGuard`, composition `Equality`, `NonNegative` or `StrictSign` for the original branch, `StrictSign` for each denominator, and `Enclosure` under `enclosure.exp-taylor@1` for each transformed original argument. Standing: Lemma; instances are CAS-checked.

**Rule (Sigmoid composition and independent replay)** · `rule:cas:enclosure-sigmoid-compose`

For a nonnegative original endpoint `z`, the quotient is `1/(1+exp(-z))`; for a negative endpoint it is `exp(z)/(1+exp(z))`. The producer and checker derive the branch from the original endpoint independently, and the checker replays each exponential premise before checking the strictly positive denominator at each exponential endpoint. The maps `e -> 1/(1+e)` and `e -> e/(1+e)` are respectively decreasing and increasing; evaluate their exact rational endpoint images in that order, then round outward once, avoiding repeated-variable interval widening. Ordered endpoints are intersected only with the registered range `[0,1]`; zero gives exactly one half. No heuristic saturation or near-zero equality shortcut is used. A bound touching zero or one does not establish equality with that limiting value. The finite exponential error and every rational rounding remain in the result (`test:unit:enclosure-sigmoid-oracle`), (`test:unit:enclosure-sigmoid-straddles`), (`test:unit:enclosure-sigmoid-tightening`).

**Rule (Sigmoid evidence and resource controls)** · `rule:cas:enclosure-sigmoid-evidence`

`EnclosureLaw::SigmoidCompose` uses the original node's `ExpEvidence` as premises for its transformed endpoint arguments; its wire format names `enclosure.exp-taylor` and version 1 explicitly before those premises. Fresh-store replay reconstructs the original scope and requires exact agreement with the checked composition, including its range intersection. Damaged arguments, tails, premise references, missing evidence, unknown versions and widened results refuse atomically. Independent product brackets supply the oracle without a Taylor path. Charged interruption and literal cumulative Work, witness, output and staging boundaries retain the existing transactional publication contract (`test:unit:enclosure-sigmoid-corruptions`), (`test:unit:enclosure-sigmoid-interruption`), (`test:unit:enclosure-sigmoid-work-pins`), (`test:unit:enclosure-sigmoid-phase-pins`), (`test:unit:enclosure-sigmoid-size-pins`).

**Example (Sigmoid resource pins)** · `ex:cas:enclosure-sigmoid-resource-pins`

For `sigmoid(1/2)` at precision 4, degree 5, working grid 18 and presentation grid 6, cold evaluation costs 675,759 Work, retained lookup 15,674 and fresh-store replay 366,672. With the scope already encoded, generation costs 296,459 and independent checking 353,245. The witness is 807 bytes; the retained receipt plus key takes 4,367 bytes and isolated publication costs 4,370 Work. Each figure has a literal N/N−1 control, retaining seven prior Work for Work boundaries and checking atomic refusal. Initial degree ceilings 5/4 and grid ceilings 18/17 distinguish a supported schedule from zero-Work refusal. Existing family pins remain unchanged (`test:unit:enclosure-sigmoid-work-pins`), (`test:unit:enclosure-sigmoid-phase-pins`), (`test:unit:enclosure-sigmoid-size-pins`).

**Theorem (Hyperbolic tangent enclosure)** · `thm:cas:enclosure-tanh-compose`

Formal schema `enclosure.tanh-compose`, version 1. The real hyperbolic tangent is enclosed by its checked exponential quotient, odd reflection, exact zero and monotone intersection with its proved range. Cancellation error remains in the bound; oddness retains every original argument and premise. Required premises: Original `DomainGuard`, composition `Equality`, `NonNegative` or `StrictSign` for the original branch, `StrictSign` for each denominator, and `Enclosure` under `enclosure.exp-taylor@1` for twice the negative original magnitude. Standing: Lemma; instances are CAS-checked.

**Rule (Hyperbolic composition and independent replay)** · `rule:cas:enclosure-tanh-compose`

For a nonnegative original endpoint `z`, the quotient is `(1-exp(-2*z))/(1+exp(-2*z))`; negative endpoints use odd reflection. The producer and checker separately derive the transformed exponential argument from the original endpoint. Every result retains and replays that exponential premise before checking each strictly positive endpoint denominator, odd reflection and monotone endpoint join. The scalar map `e -> (1-e)/(1+e)` is decreasing; its exact images at the exponential endpoints, outward rounded, avoid the dependency widening of an interval quotient. Intersection is only with the registered range `[-1,1]`. Exact zero remains zero; near-zero cancellation does not manufacture a singleton, and a bound touching a limiting endpoint does not prove equality with it. Independent product brackets, exact values, reflection and sign-crossing boxes exercise these distinctions (`test:unit:enclosure-tanh-oracle`), (`test:unit:enclosure-tanh-straddles`), (`test:unit:enclosure-tanh-tightening`).

**Rule (Hyperbolic evidence and resource controls)** · `rule:cas:enclosure-tanh-evidence`

`EnclosureLaw::TanhCompose` names `enclosure.exp-taylor@1` in its wire framing and uses the original node's `ExpEvidence` for its transformed endpoints. The decoder admits interval records through their validated constructor; independent replay reconstructs every original join and requires exact agreement with the composed bound. Missing premises, damaged arguments or tails, reflected results from the wrong branch and widened intersections refuse atomically. Nested sigmoid and hyperbolic nodes retain exactly the laws encountered by replay. Finite ceilings and charged interruption retain the existing outcome and publication contracts (`test:unit:enclosure-tanh-corruptions`), (`test:unit:enclosure-tanh-composition-inventory`), (`test:unit:enclosure-tanh-interruption`), (`test:unit:enclosure-tanh-work-pins`), (`test:unit:enclosure-tanh-phase-pins`), (`test:unit:enclosure-tanh-size-pins`).

**Example (Hyperbolic resource pins)** · `ex:cas:enclosure-tanh-resource-pins`

For `tanh(1/2)` at precision 4, degree 6, working grid 22 and presentation grid 6, cold evaluation costs 871,870 Work, retained lookup 15,678 and fresh-store replay 466,844. With scope already encoded, generation costs 395,759 and independent checking 453,415. The witness is 805 bytes; the retained receipt plus key takes 4,369 bytes and isolated publication costs 4,372 Work. Every figure has a literal N/N−1 control, retaining seven prior Work for Work boundaries and requiring atomic refusal. Initial degree ceilings 6/5 and grid ceilings 22/21 distinguish evaluation from zero-Work refusal. Sigmoid and earlier family pins remain unchanged (`test:unit:enclosure-tanh-work-pins`), (`test:unit:enclosure-tanh-phase-pins`), (`test:unit:enclosure-tanh-size-pins`).

**Decision (Physical scalar input premises)** · `dec:cas:scalar-kernel-family-premises`

The version-three extension of (`req:cas:scalar-kernel-record-checker`), implemented by (`rule:cas:scalar-kernel-family-inputs`), uses a family-input law naming the original free Real scalar (or, in version four, the selected entry of a one-entry free Real matrix), the exact included rational box `[lower,upper]`, and qualified context-and-slot references to its two endpoint assumptions. Each assumption must state the corresponding nonnegative source-minus-lower or upper-minus-source expression in an ancestor of the certificate context; source identity, endpoints and scope are checked exactly. The assumptions remain in every enclosure, selection and portable proof dependency closure, including after certified membership is discharged. Bindings retains the corresponding physical declaration and source snapshot; CAS does not interpret a provenance string as source identity. An ordered, nonempty box is a declared physical-model premise, not a theorem that a measurement obeys that model. This implements the root decision design's Mathematical replay and physical assumption scope contract for explicit scalar boxes; version-one and version-two closed receipts keep (`rule:cas:scalar-kernel-wire`).

**Decision (Exact affine scalar reading correspondence)** · `dec:cas:scalar-kernel-affine-reading`

The version-four mapped-input extension of (`rule:cas:scalar-kernel-affine-inputs`) names the retained CAS affine reading definition, its original scalar source, and exact rational scale and offset. The checker compares both coefficients with that definition before transporting the full input box: for `y = scale*x + offset`, both endpoint images must lie in the recorded output interval, including reversed order for negative scale. Matrix must obtain the definition and coefficients from the original bindings reading and retain their identity with the source lease. A bare declared result symbol or equal numerical center does not supply this equation. The input assumptions of (`dec:cas:scalar-kernel-family-premises`) survive transport; statistical readings, non-affine recipes and `MatrixKernel` remain outside (`req:cas:scalar-kernel-record-checker`).

**Decision (Nominal and physical coverage remain distinct)** · `dec:cas:scalar-kernel-family-refusals`

A family receipt authenticates its source and exact assumed box before checking inclusion in the executed input interval. A mutated source box or mismatched qualified premise refuses at `scalar kernel family premise`; a recorded nominal singleton that omits any part of an authenticated non-singleton family refuses at `scalar kernel family coverage` (`test:integration:decision-kernel-family-box-forgery`), (`test:integration:decision-kernel-family-source-forgery`), (`test:integration:decision-kernel-family-nominal-forgery`). A changed declared scale or offset refuses at `scalar kernel reading map` before affine arithmetic replay under (`rule:cas:scalar-kernel-affine-inputs`), (`test:integration:decision-kernel-mapped-family-scale-forgery`), (`test:integration:decision-kernel-mapped-family-offset-forgery`). Existing native-set truncation continues to refuse under (`rule:cas:scalar-kernel-native-inputs`).

**Example (Open input coverage refusal costs)** · `ex:cas:scalar-kernel-input-coverage-baseline`

The version-two four-record quotient proposal for `a/(1/4)` on the admitted interval `a ∈ [1,2]` carries the entire input box but only a closed nominal source. It refuses as `UnsupportedCertificate` at `scalar kernel coverage` after 1,283 cumulative Work including 17 prior units; the `((2*a)+1)/(1/4)` twin refuses there after 3,493. Literal `1,283/1,282` and `3,493/3,492` boundaries use fresh stores and preserve every source graph record (`test:integration:decision-kernel-family-coverage-baseline`), (`test:integration:decision-kernel-mapped-coverage-baseline`). Original-target constant admission refuses before input or endpoint-law replay; supplying a wider numerical box alone cannot implement the retained-premise and reading-definition contracts of (`dec:cas:scalar-kernel-family-premises`), (`dec:cas:scalar-kernel-affine-reading`).

**Rule (Conditional scalar family receipt)** · `rule:cas:scalar-kernel-family-inputs`

Version three adds `ScalarKernelLaw::Family` with the original scalar source, exact source box and two qualified endpoint assumptions of (`dec:cas:scalar-kernel-family-premises`). The full native center-and-radius set must contain that box, and the recorded input interval must contain the native set. After authenticating family premises and their complete native coverage, a metered traversal matches every original operand to the backward record inventory before non-family arithmetic replay; an equal proposed result box for a different source refuses at `scalar kernel family original` (`test:integration:decision-kernel-family-original-forgery`). This semantic check is necessary even when a forgery substitutes both the request target and its matching certificate scope key. Every later endpoint relation is independently replayed. The checker retains the qualified assumptions in scalar membership and Integer selection proofs and retains their source/context dependencies in portable encoding. Closed lattice consumers refuse this conditional grammar until they can retain its assumptions. Version three retains its free-scalar leaf rule; selected entries use version four. Earlier versions keep their exact bytes and costs under (`rule:cas:scalar-kernel-wire`).

**Example (Explicit family receipt and forgery costs)** · `ex:cas:scalar-kernel-family-costs`

The four-record `a/(1/4)` receipt with the explicit premise `a ∈ [1,2]` costs 22,016 cumulative Work including 17 prior units, with fresh `22,016/22,015` boundaries and no graph mutation (`test:integration:decision-kernel-family-receipt`), (`test:integration:decision-kernel-family-work-boundary`). A changed family lower endpoint or original source refuses at `scalar kernel family premise` after 1,460 cumulative Work; a nominal singleton relabelled as family coverage refuses at `scalar kernel family coverage` after 3,323 (`test:integration:decision-kernel-family-box-forgery`), (`test:integration:decision-kernel-family-source-forgery`), (`test:integration:decision-kernel-family-nominal-forgery`). A substituted original target with a matching substituted scope key refuses at `scalar kernel family original` after 11,909 cumulative Work, with fresh `11,909/11,908` boundaries (`test:integration:decision-kernel-family-original-forgery`). These explicit assumptions supplement the arithmetic receipt of (`rule:cas:scalar-kernel-family-inputs`) and prove no measurement model.

**Rule (Exact scalar affine reading receipt)** · `rule:cas:scalar-kernel-affine-inputs`

Version four adds `ScalarKernelLaw::Reading` naming an actual transparent scalar `AffineReading` definition, its earlier family-input record and exact rational scale and offset. The checker compares both coefficients with the definition and matches its selected source to the original family before replaying the map. Both exact endpoint images must lie in the recorded result interval, including reversed order for negative scales (`test:integration:decision-kernel-mapped-family-receipt`), (`test:integration:decision-kernel-mapped-family-negative-scale`). The original-expression traversal matches the definition handle itself; a bare result declaration does not supply the equation. The family may be a free scalar or a selected scalar entry of a literal one-entry free Real matrix. Both qualified source assumptions and the definition dependency survive selection and portable replay under (`rule:cas:scalar-kernel-family-inputs`), (`rule:cas:scalar-kernel-wire`). Statistical readings, larger coordinate families and general recipes remain outside this form.

**Example (Affine receipt and coefficient forgery costs)** · `ex:cas:scalar-kernel-affine-costs`

On the explicit family `a ∈ [1,2]`, the two-record `2*a+1` receipt costs 10,214 cumulative Work and the negative-scale `-2*a+1` receipt costs 10,278, each including 17 prior units. Fresh `10,214/10,213` and `10,278/10,277` boundaries preserve graph state and caller limits (`test:integration:decision-kernel-mapped-family-receipt`), (`test:integration:decision-kernel-mapped-family-negative-scale`). A changed scale or offset independently refuses as `EndpointMismatch` at `scalar kernel reading map` after 4,689 cumulative Work (`test:integration:decision-kernel-mapped-family-scale-forgery`), (`test:integration:decision-kernel-mapped-family-offset-forgery`). These are exact receipt costs; executed coefficient imports and live source ownership retain separate owners under (`dec:cas:scalar-kernel-affine-reading`).

**Theorem (Positive-base rational power enclosure)** · `thm:cas:enclosure-positive-power`

Formal schema `enclosure.positive-power`, version 1. A strictly positive base raised to its fixed reduced rational exponent lies in the checked route enclosure. Integral squaring, repeated roots and logarithm-exponential composition denote the same real power; negative exponents reverse endpoint order through reciprocal. Required premises: Original `DomainGuard`, `StrictSign` for the base, exact `Equality` for exponent and route identity, `IntegerRange` for bounded powers and roots, and `Enclosure` under each component schema actually used. Standing: Lemma; instances are CAS-checked.

**Rule (Positive-base power routes)** · `rule:cas:enclosure-positive-power`

`Operator::PositivePower` takes an original real base and a literal canonical rational exponent. The finite profile admits numerator magnitudes of at most 63 bits and denominator magnitudes of at most 64 bits; evaluation also checks `IntegerExponent` for the numerator magnitude and repeated-root count. Strict positivity is checked before exponent zero returns one. Integral exponents use squaring, power-of-two denominators use successive checked grid roots followed by integral powers, and other denominators use the checked logarithm, exact rational scaling and checked exponential. Negative exponents take a separated reciprocal and reverse endpoint order. The existing zero-capable half-power operator keeps its original contract. Unsupported exponent syntax refuses at preflight; no negative-base or arbitrary-real-exponent meaning is introduced (`test:unit:enclosure-power-routes`), (`test:unit:enclosure-power-domains`), (`test:unit:enclosure-power-boxes`).

**Rule (Power evidence and independent replay)** · `rule:cas:enclosure-power-evidence`

`PowerEvidence` records the original node index, `PowerRoute`, successive root bounds and the analytic route's logarithm bound. Component records explicitly name their registered laws and versions. The receiver derives the route from the original reduced exponent, checks every root by squared inequalities or every analytic component by its independent checker, and reconstructs the monotone result without the power producer. The original request, context and ordered box remain in the receipt and retention key. Missing or changed premises, wrong routes, widened bounds and wrong source joins refuse atomically; fresh-store replay rechecks the complete closure. Charged interruption publishes no partial judgment (`test:unit:enclosure-power-corruptions`), (`test:unit:enclosure-power-interruption`), (`test:unit:enclosure-power-work-pins`), (`test:unit:enclosure-power-phase-pins`).

**Example (Power resource boundaries)** · `ex:cas:enclosure-power-costs`

At requested precision 4, the `4^(1/2)` fixture costs 66,644 Work cold, 16,285 retained and 42,993 on fresh-store replay; isolated generation costs 12,587 and checking 32,398. Each has a literal one-unit-short refusal. Its witness is 688 bytes, publication footprint 3,224 bytes and working grid 12; each boundary has its one-less control. Existing `IntegerExponent` ceilings bound both numerator magnitude and root repetition, witnessed at 256/255 and 63/62. Nontrivial analytic-route containment and fresh replay use requested precision zero under the unchanged Work allowance; the stricter `2^(1/3)` request exhausts that allowance without publishing a partial bound. These are supported finite requests, not a promise that every request finishes within the same allowance (`test:unit:enclosure-power-routes`), (`test:unit:enclosure-power-size-pins`), (`test:unit:enclosure-power-exponent-pins`), (`test:unit:enclosure-power-exhaustion`), (`test:unit:enclosure-power-preflight`).

**Theorem (Smooth first-derivative enclosure)** · `thm:cas:enclosure-smooth-derivative`

Formal schema `enclosure.smooth-derivative`, version 1. The closed first-derivative identities and ordered chain rules enclose the derivative of the original supported expression over its complete ordered coordinate box. Strict domains establish smoothness on a neighborhood; a midpoint or callback grants no authority. Required premises: Original `DomainGuard`, reconstructed `Differentiable` and `Derivative` identities, exact `Equality` of the original coordinate and ordered source, `NonZero` or `StrictSign` for required domains, and separate full-box `Enclosure` premises for every constituent. Standing: Lemma; instances are CAS-checked.

**Rule (Closed full-box derivatives)** · `rule:cas:enclosure-derivative-grammar`

`Operator::Derivative` names the original declared coordinate. The supported first-order grammar contains rational arithmetic, exponential, logarithm, sigmoid, hyperbolic tangent and positive-base rational powers. Ordered sum, difference, product, quotient and chain rules operate on complete boxes. Exponential uses its checked value; logarithm requires a positive input and uses its reciprocal; sigmoid uses `s(1-s)` and hyperbolic tangent uses `1-t*t`. For a positive-base power with fixed rational exponent `r`, the checked identity `r*v/x = r*x^(r-1)` uses the original power value `v` and a strictly positive base `x`; square roots require the same strict premise. A zero root value alone grants no smooth derivative. Higher derivatives and unsupported operators refuse at preflight (`test:unit:enclosure-derivative-oracles`), (`test:unit:enclosure-derivative-identities`), (`test:unit:enclosure-derivative-regularity`).

**Rule (Derivative identity and enclosure are separate evidence)** · `rule:cas:enclosure-derivative-evidence`

Each `DerivativeEvidence` joins one original subtree and coordinate to ordered `DerivativeStep` records. Each step carries a closed `DerivativeRule` and a separate interval. Replay rebuilds the source schedule, re-derives the identity and its domain from the original operator, and independently reconstructs the interval by exact endpoint relations. Neither a supplied derivative expression nor a midpoint evaluation is accepted. Original context and coordinate order remain in the request and retention key; a missing identity, changed bound or changed join refuses transactionally. These certificates assert the first derivative on the complete stated box, not a local solver or a complete Jacobian (`test:unit:enclosure-derivative-corruptions`), (`test:unit:enclosure-derivative-interruption`), (`test:unit:enclosure-derivative-coordinates`), (`test:unit:enclosure-derivative-chain-box`).

**Example (Derivative resource boundaries)** · `ex:cas:enclosure-derivative-costs`

For the derivative of `x*x` on the singleton box `x=1` at requested precision 4, cold evaluation costs 128,474 Work, retained lookup 21,245 and fresh-store replay 75,553. Isolated generation costs 38,034 and checking 61,556. Every figure has its literal one-unit-short refusal. Witness bytes are pinned at 936/935, publication bytes at 4,609/4,608 and the working grid at 12/11; publication Work also has the 4,612/4,611 boundary after seven previously consumed units. No earlier family pin or resource ceiling changes (`test:unit:enclosure-derivative-work-pins`), (`test:unit:enclosure-derivative-phase-pins`), (`test:unit:enclosure-derivative-size-pins`).

**Theorem (Clamp values and generalized derivatives)** · `thm:cas:enclosure-clamp-generalized`

Formal schema `enclosure.clamp-generalized`, version 1. The closed clamp composition encloses its branchwise values. Under the checked continuous smooth responsive extension, its generalized first derivative is enclosed by the responsive derivative above the wall, zero below it, and their convex hull at a touching or crossing box. An uncertain wall is included throughout; no classical derivative at a kink follows. Required premises: Original `DomainGuard`, exact `Equality` at the common join, `Cover` of the constant and responsive regions, and `Enclosure` for values; generalized derivatives additionally require reconstructed `Differentiable` and `Derivative` premises on the complete responsive extension, with every strict domain retained. Standing: Lemma; instances are CAS-checked.

**Rule (Original clamp composition)** · `rule:cas:enclosure-clamp-grammar`

`Operator::ClampFloor` denotes `max(x,a)` for an original free real coordinate `x` and a rational wall or an independent wall parameter. A parameter's complete rational interval is retained in the original ordered request. The ordinary value traversal evaluates the outer supported expression on the full clamped interval, enclosing the hull of the constant and responsive values without evaluating the outer expression on discarded inputs below the wall. Producer maximum arithmetic and independent exact endpoint selection agree (`test:unit:enclosure-clamp-branches`), (`test:unit:enclosure-clamp-uncertain-wall`).

**Rule (Generalized conclusion and responsive regularity)** · `rule:cas:enclosure-clamp-regularity`

`Operator::GeneralizedDerivative` admits only the real scalar field; complex queries refuse during sort admission while ordinary complex derivatives keep their existing meaning (`test:unit:enclosure-clamp-real-sort`). It is a terminal enclosure query over all generalized slopes, with threshold goals quantified over that entire enclosure; it is not admitted as an ordinary scalar operand. It identifies the original coordinate and a single `g(max(x,a))` construction; repeated references to that same floor are permitted, but unclamped occurrences of `x`, different floors and nested derivative requests grant no authority. The closed smooth rules establish continuity and a bounded responsive derivative on the complete clamped interval, including the wall. The floor slope is zero strictly below all possible walls, one strictly above them, and `[0,1]` on a touching, crossing or uncertain join. Ordered chain rules then enclose the generalized derivative, with zero on the constant branch. This is an `x` derivative at fixed wall, not a wall derivative. Fourth roots require positive inner quantities for bounded responsive derivatives; a singular wall refuses the derivative while separately checked values remain valid. `Operator::Derivative` does not admit clamp expressions, and no classical derivative at a kink, smooth local solver or Krawczyk capability follows (`test:unit:enclosure-clamp-regularity`), (`test:unit:enclosure-clamp-activation-box`), (`test:unit:enclosure-clamp-source`), (`test:unit:enclosure-clamp-straddle`), (`test:unit:enclosure-clamp-corruptions`).

**Rule (Clamp replay and transactional refusal)** · `rule:cas:enclosure-clamp-replay`

Replay rebuilds the original composition and checks the wall, branch coverage, exact common join, full-box value relations and each separate regularity and slope premise. The wire inventory names `enclosure.clamp-generalized@1` and only the primitive laws actually used; it never presents the generalized conclusion as `enclosure.smooth-derivative@1`. Changed branch identities, narrowed bounds, a dropped premise, a changed scope or a false classical conclusion refuse before anonymous-lemma publication. Charged interruption leaves the earlier store unchanged (`test:unit:enclosure-clamp-corruptions`), (`test:unit:enclosure-clamp-interruption`), (`test:unit:enclosure-clamp-replay-interruption`), (`test:unit:enclosure-clamp-branches`).

**Example (Clamp resource boundaries)** · `ex:cas:enclosure-clamp-costs`

For the generalized derivative of `max(x,1)*max(x,1)` on `x=0` at requested precision 4, cold evaluation costs 178,397 Work, retained lookup 25,856 and fresh-store replay 102,236. Isolated generation costs 57,957 and checking 84,235. Each literal has its one-unit-short refusal after seven prior Work units. Witness bytes are pinned at 1,195/1,194, publication bytes at 6,194/6,193 and publication Work at 6,197/6,196 and the grid at 12/11. The old family pins and all resource ceilings stay unchanged (`test:unit:enclosure-clamp-work-pins`), (`test:unit:enclosure-clamp-phase-pins`), (`test:unit:enclosure-clamp-size-pins`).

**Rule (Analytic power precision and caller Work)** · `rule:cas:enclosure-power-caller-work`

The `LogExp` route attains absolute widths of `2^-4`, `2^-8` and `2^-16` for bases `1/2` and `2`, each at exponents `1/3` and `-2/3`, with an explicit caller/store Work ceiling of 10,000,000 and every other default ceiling unchanged. The policy keeps two rounds, reduction ceiling one, term ceiling 64 and grid ceiling 64; every fixture completes in its first round. The previous `2^(1/3)` precision-four exhaustion is specifically the default Work ceiling of 2,000,000: changing only Work permits completion at 2,142,808. A larger operation allowance cannot bypass a smaller permanent store allowance. Cold evaluation costs from 2,142,808 to 4,995,707 across these twelve cases; isolated generation and independent checking account for all but 37,077 to 38,927 of that Work. Literal success/refusal boundaries preserve seven prior units, and exact scalar cubing checks both endpoints independently of the analytic route (`test:unit:enclosure-power-limiting-resource`), (`test:unit:enclosure-power-useful-precision`), (`test:unit:enclosure-power-analytic-work-pins`), (`test:unit:enclosure-power-analytic-phase-pins`).

**Rule (Complete rational interval floor cover)** · `rule:cas:pi-interval-cover`

`PiIntervalCover::check` proves the proposed first and last floor cells of a closed rational interval using an independently checked Machin certificate. It retains every integer between those endpoints and materializes any requested member with exact rational-plus-pi endpoints and the half-open `[0,2*pi)` convention. Proposed indices are checked endpoints, never search cutoffs. Signed indices, exact zero and all interior cells retain their original identity. An insufficient pi enclosure, false endpoint cell or resource refusal returns no cover. This closed mathematical owner introduces no native membership judgment, numerical value, physical meaning or new theorem schema.

**Rule (Complete nonnegative zero family and overlap)** · `rule:cas:pi-zero-family`

`PiZeroFamily` checks a positive rational denominator interval and retains every nonnegative integer without a last index. Each closed member has endpoints `2*pi*n/a_max` and `2*pi*n/a_min`. `PiZeroTail` checks both `N*w>=a_min` and `(N-1)*w<a_min`; positive width proves continued overlap, and unbounded increasing endpoints prove the connected infinite suffix. It retains the epoch and the last separate index. Zero spread refuses a finite tail without truncating the original family. Exact coefficients, integer inspection and retained ownership spend the caller's existing limits; no numerical heap value or physical feasibility assertion enters this mathematical certificate.

**Rule (Eventual affine-width full-turn horizon)** · `rule:cas:pi-width-horizon`

`PiWidthHorizon` checks the nonnegative future width `offset+slope*t` with nonnegative slope and an explicit future reference. Reused checked pi evidence distinguishes a finite affine-pi threshold, a constant-width infinite horizon, an already-full reference and an unresolved reference comparison. The positive-slope threshold derives exactly as `(2*pi-offset)/slope`; it is never inferred from an inverse-family cutoff. This mathematical certificate asserts an interval-width fact only; the physical owner must supply the retained joint feasible image and its total existence evidence.

**Rule (Unpruned integer tuple candidate domains)** · `rule:cas:integer-tuple-domain`

`IntegerTupleDomain` represents the complete mathematical Cartesian domain `Z^d`. Exact membership checks coordinate count, arbitrary-precision rational component limits and integrality without converting indices to machine integers. The domain has no magnitude cutoff and asserts no feasibility, selected branch or physical equation. Admission and membership spend the caller's existing cumulative ledger.

## Prepared exponential schedule authority · `sec:cas:prepared-expm1`

**Theorem (Unreduced binary64 expm1 schedule)** · `thm:cas:enclosure-expm1-horner`

Formal schema `enclosure.expm1-horner`, version 1. Under the admitted binary64 environment, the checked separate multiply/add alternating Horner program and outward endpoint export enclose exp(x)-1 and satisfy the relative endpoint target. Zero is exact after validation. Required premises: Original exp(argument)-1 scope and ordered domain; alternating Taylor remainder and positive magnitude bound; independently checked coefficients, every rounded stage, gradual underflow, nearest input import, identity restoration and explicit binary64 endpoint export. Standing: Lemma; instances are CAS-checked.

This is a closed conditional theorem for exp(x)-1 on -2<=x<=0. It does not change `enclosure.exp-taylor` or any other enclosure law. `Cas::prepare_expm1` proposes a finite schedule, `Cas::check_expm1` independently checks it against the original unsimplified expression and context, and `Cas::propose_expm1` returns untrusted evidence only. This authority executes no native kernel and admits no FMA interpretation. Environment revision one means binary64 round-to-nearest ties-to-even, gradual underflow, separate correctly rounded multiply and add, no excess precision or fast math, and an unchanged admitted floating environment. The later executor must discharge its environment and compiler/profile obligations; exact checking does not certify an arbitrary executable.

**Definition (Finite schedule and claim)** · `def:cas:prepared-expm1-program`

For a=-x, imported magnitude alpha=RN(a), and N>=1, let `G_N(a)=sum` from j=0 to N-1 of (-a)^j/(j+1)!. Coefficient `c_j` is the nearest ties-to-even positive p-bit dyadic to 1/(j+1)!, stored exactly as a bounded significand and exponent, with 2<=p<=53. Initialize `h=c_(N-1)`, then descend through j=N-2,...,0 with `t=RN(-alpha*h)` and `h=RN(c_j+t)`, finally `y=RN(-alpha*h)`. Every multiply and add is a distinct stage; coefficient imports are exact binary64 values, while coefficient approximation is separately bounded. The checked original expression is exp(argument)-1, with a rational point or one original free Real coordinate and its ordered rational box. Nonzero operand endpoints below 2^-1022 in magnitude refuse; exactly zero is admitted. Internal and final subnormal results remain allowed. Only after complete claim and proof validation does a zero operand return exactly zero.

**Rule (Independent analytic and native checking)** · `rule:cas:prepared-expm1-proof`

The omitted alternating terms decrease with ratio at most 2/(N+2)<1; the absolute tail is at most a^(N+1)/(N+1)!. Since exp(a)>=1+a, |expm1(-a)|>=a/(1+a)>=a/3 for 0<a<=2. Consequently the relative truncation is at most 3*a^N/(N+1)!. The checker reconstructs factorials multiplicatively and checks the uniform absolute and relative tails 2^(N+1)/(N+1)! and 3*2^N/(N+1)!. It checks each coefficient against exact adjacent-dyadic midpoints, including ties, independently of the producer's binade-and-floor selection. The producer rounds error witnesses upward on a 128-bit dyadic proof grid; the checker does not use that procedure and accepts only the independently reconstructed inequalities.

Write u=2^-53 and eta=2^-1075. Each primitive rounding satisfies `|RN(z)-z|<=u*|z|+eta`, including gradual underflow. If B bounds an ideal partial polynomial and E its native error, multiplication by -alpha has ideal magnitude 2B and error at most `2E+u*(2B+2E)+eta`. Adding `c_j` has error at most `E_product+|c_j-1/(j+1)!|+u*(2B+E_product+c_j)+eta`. The checker requires these stages in order and bounds every resulting magnitude plus error below 16, excluding overflow. The final multiplication is checked too. These uniform stage witnesses do not divide a global absolute roundoff bound by a tiny operand: the final error is also reconstructed in units of the original a using the pre-final B and E.

**Rule (Import, nominal error and ordered endpoint export)** · `rule:cas:prepared-expm1-export`

For an admitted nonzero a, eta/a<=u and |alpha-a|<=2u*a, while alpha remains in `[0,2]`. The derivative of expm1(-a) has magnitude at most one there. Put tau=2^N/(N+1)!, and let `C>=3u+(1+2u)*(E+u*(B+E)+tau)`. Then `|y-expm1(-a)|<=a*C`; this is numerical-only error, independent of endpoint slack. Identity output restoration contributes exactly zero. The proof carries explicit import-ratio and restoration-error references, and binds the stored ordered binary64 L/U representation. For boxes the lower and upper computations keep their original endpoint associations. A centre/radius consumer needs its separately checked reading and any recentering error; this theorem does not identify endpoint slack with numerical-only error or add that error twice to a complete radius.

Choose q=2^-b with 0<=b<=1074 and `q*(1-2u)>=C`. The specified export is `r=next_up(RN(alpha*q))`, `L=next_down(RN(y-r))`, `U=next_up(RN(y+r))`. For any finite value in these bounded ranges, the composed nearest-and-neighbour step changes the exact value by at most `g*|z|+J*eta`, where `F=(1+u)*(1+2u)`, g=F-1 and J=3+2u; this follows from the nearest bound and a neighbour gap at most `2u*|RN(z)|+2eta`. Thus `R=F*(1+2u)*q+J*u` bounds r/a, and `T=3*(C+R+g*(1+C+R)+J*u)` bounds each relative endpoint slack. The checker requires the published T to dominate this expression and T<=2^-bits. The zero-only domain bypasses division and endpoint target inequalities through its exact validated shortcut, but not the coefficient, stage, scope or framing checks. No universal point-width promise is introduced.

**Rule (Bounded preparation, retention and replay)** · `rule:cas:prepared-expm1-resources`

`Policy` bounds degree, coefficient precision, complete candidate attempts, target exponent and reserved checking Work. The implementation admits at most 128 terms and 53 coefficient bits; its default searches increasing degrees through 64 with 53-bit coefficients. These are finite preparation choices, not a fixed degree promise. A candidate is selected only when its complete endpoint proof meets the target. Search exhaustion returns `TargetNotCertifiable`, as does a nonzero target smaller than this checker's unavoidable 18u lower bound; this is a conservative schedule limitation, not a universal binary64 impossibility claim. Budget exhaustion stays an original typed `Fault` with its spent prefix. Arithmetic component/intermediate bits, integer exponents, proof nodes, witness bytes, staged/retained bytes, graph capacity and Work retain their shared finite ceilings. The portable `NRZXM1P1` framing admits version one only and bounds lengths before reserving vectors. All three public routes intersect caller storage ceilings with permanent store limits and restore the caller ceilings on every return without refunding Work. Requests, existing graph retention, candidates, checking workspace, result copies and key buffers reserve their simultaneous live payload before allocation; nested arithmetic and encoding use the remaining allowance. Producer vector slots are prepaid before construction. Direct requests and proofs validate fixed-width counts and inventory ceilings before their prepaid size walks; visited-record counters expose early refusal. Replay keeps the reconstructed claim reservation through publication. A moved candidate scope and each pending publication buffer transfer their reservation at the ownership boundary instead of adding a second reservation for the same bytes. A retained immutable key is shared by inventory, interning index and rollback journal instead of copied into three owned buffers. Warm hits check every retained rational against the active component ceiling before copying, including exact-zero proofs, and scans authenticate later eligible candidates after stale ones.

The statement key contains the complete original canonical scope, exact box, relative target, environment and ordered-endpoint representation revision, degree, coefficient precision, exact coefficients, separate operation schedule and export multiplier. A separate proof-byte key includes every checked bound. Addresses, runtime observer state and arrival order are absent. Lookup precedes coefficient construction; retained authority is a graph-owned anonymous judgment with original-target and context edges, an authenticated checked-evidence edge, store ownership and rollback namespace. Cold and receiving-store paths check the complete original claim; stale authority must replay. Publication uses the existing all-before-any preflight and rollback journal. A hit charges original claim/key work, lookup, authentication and copying, but constructs no coefficients and performs no proof replay.

**Rule (Prepared route observation and controls)** · `rule:cas:prepared-expm1-observation`

Preparation, lookup, proposal, independent proof, replay and publication use `Budget::with_work_phase` on the same cumulative CAS ledger. Construction counts distinguish attempts at preparation, lookup, coefficient/proof construction, checking and publication; refused attempts retain their consumed prefix. Inventory counters distinguish admitted proof and coordinate records actually visited; their traversal tariff is prepaid on the same ledger. Observation adds no Work tariff and no second ledger. Public controls use unsorted distinct original points, the whole admitted box, exact zero, the boundary a=2, a normal operand with a subnormal true result, typed coefficient/stage/tail/import/export mutations, a degree one too low, changed original claims, and exact-limit/one-below resource checks (`test:integration:prepared-expm1-boundaries`), (`test:integration:prepared-expm1-mutations`), (`test:integration:prepared-expm1-original-claim`), (`test:integration:prepared-expm1-resource-controls`). Independent exact-rational controls reconstruct nearest binary64 values by adjacent-value search, coefficients by factorials, and endpoint truth by alternating-series brackets; they check the rounded schedule, analytic remainder, numerical-only error and actual endpoint slack. The non-dyadic operand -1/3 is admitted with nonzero checked import error, and an understated import bound refuses. Large-scope, retained-payload, permanent-limit, component-limit and stale-candidate controls exercise the resource and reuse boundaries independently of the footprint formula.

The whole-route Work boundary is an implementation-measured regression pin, distinct from the independently specified degree-one entry tariff. Exact publication-peak controls derive the live inventory from a large original scope, including the retained-owner case; a candidate-transfer control isolates that move from earlier scope reconstruction. Production publication inside a live transaction checks the inventory, index and rollback journal allocation identities and their release on commit and rollback (`test:integration:prepared-expm1-publication-peak`), (`test:unit:prepared-expm1-candidate-transfer`), (`test:unit:prepared-expm1-production-key`). Million-record malformed inventories and an admitted traversal with exhausted Work refuse before any record visit (`test:integration:prepared-expm1-inventory-order`).

## Conditional LC root family · `sec:cas:lc-positive-root-family`

**Theorem (Conditional LC source substitution)** · `thm:cas:lc-source-substitution`

Formal schema `lc-source-substitution`, version 1. For every assignment to the listed original source declarations in their recorded order (including repeated positions), under the exact root context, admissible region, fibres and retained constraints, simultaneous substitution of the registered positive-root law into the original target DAG preserves its conditional forward enclosure conclusion. Root input binders and endpoint binders retain their original order and remain distinct classes. Required premises: The exact root context and ordered root constraints, source-domain extras, declared source leaves, positional substitution, positive root premises and original native enclosure obligations; no image converse or source independence is inferred from equal numerical values. A bindings consumer checks completeness and order against its physical declaration inventory. The ordinary receipt is store-scoped; indexed construction additionally retains a checked graph judgment for the same conditional claim. Standing: Lemma; instances are CAS-checked.

**Rule (Indexed LC source-substitution retention)** · `rule:cas:lc-source-substitution-indexed-retention`

`Cas::construct_lc_root_indexed` and `Cas::construct_lc_source_substitution_indexed` use a caller-held `ExactCacheSession` beside the retained mutable store. Each full canonical statement is compared in admission order; substitution also compares its proof transcript and binds the supplied authenticated root graph identity. The current root checker and constructor fix one valid transcript per request through their closed recipe, binder and ordered relation checks; a future schema admitting several valid transcripts would already distinguish them through that graph identity. A hit authenticates the live checked-evidence edge and root dependency without rerunning the conditional derivation. A miss checks the original claim and publishes the source substitution as a graph-owned anonymous judgment with disjoint kind tag 7, original target-to-judgment checked evidence, ordered original dependencies and a typed dependency on the root judgment. The ordinary source-substitution receipt remains local and does not publish this graph node. Indexed calls refuse nested graph transactions with `InvalidCode::Reference`; a capacity refusal inside graph publication also advances the rollback namespace and invalidates session references until independently checked readmission. The session retains complete keys and references but no duplicate checked result payload. The optional `ExactWarmIndex` holds bounded references to the same live graph owner and is probed before the session index. It does not make a released or destroyed store authoritative after a full flush. (`test:unit:exact-cache-root-mutable-second-preparation`), (`test:unit:exact-cache-substitution-mutable-second-preparation`), (`test:unit:exact-cache-session-foreign-owner-and-epoch-invalidation`), (`test:unit:exact-cache-substitution-graph-edge-rollback`), (`test:unit:exact-cache-root-substitution-mutations`), (`test:unit:exact-cache-root-substitution-expected-replay`), (`test:unit:exact-cache-ordered-probes-batch-collision`), (`test:unit:exact-cache-lookup-and-admission-locality`), (`test:unit:exact-cache-root-substitution-boundaries`), (`test:unit:exact-cache-indexed-nested-transaction-refusal`) and (`test:unit:exact-cache-anonymous-lemma-168-bytes`).

Indexed root and substitution prepay one typed-closure discovery tariff before key construction and both lookups; it covers comparisons, eligibility and selected hit copying while graph authentication retains its ordinary charges. Unrelated entries and their search depth add no Work under the retained-map maintenance rule of the CAS design. Each reached session or warm admission pays a separate request-derived retention tariff; a miss then pays its family's construction tariff and runs the independent checker and graph publication. Session retained bytes count each entry header and complete statement-key capacity in a lazy vector; proof `Arc` bytes remain graph-owned. Existing session history contributes to retained residence, but not an individual call's staged peak or `OutputBytes` check. The indexed substitution graph payload counts the returned receipt inventory copied into the node, the separate kind-qualified canonical wire key, anonymous node and boxed record headers, and an 18-byte shared-key allowance. Original graph nodes are counted once; the caller ledger checks simultaneous staged history, wire, graph and output residence before publication. These formulas describe only this opt-in route and compose with the adopted ordinary substitution construction tariff.

The warm variants preflight a complete-key copy, one entry header and any oldest eligible eviction before graph publication. A session hit may also admit that already authenticated proof to a newly supplied warm index after the output preflight; a warm hit leaves the session and serial unchanged. Eviction records retain serial and logically recovered byte count until the configured history ceiling; a full history or exhausted serial refuses the entire call rather than silently returning an unadmitted hit. A rollback epoch makes prior references ineligible and a fresh checked admission receives a new nonwrapping serial. Releasing the index bulk-drops the owner's references and history without map maintenance or Work; the graph theorem remains owned by the retained store. Each reached warm admission prepays its own 1+N+I+B+P retention tariff; planned victims and their history updates add no further Work. Public pin and unpin are caller-local serial searches without a budget argument and charge no logical Work. Warm lookup and admission do not charge by the number of entries or history records, following ``rule:nrz:cas-backend-work``. At the mapped-cover fixture, a warm root hit uses 143,561 Work against the ordinary cold root's 150,865 (95.16%), or 48.73% of this fixture's 294,630 first opt-in call including both admissions; a warm substitution hit uses 169,428 Work against the ordinary substitution call's 169,428 (100.00%, equal Work), and 82.64% of this fixture's 205,024 first warm-indexed call. Complete canonical key construction remains a substantial part of each hit under ``rule:nrz:tiles-streams-cache-charge``. The two live references account for 6,957 and 6,837 bytes, 13,794 in all, before any 16-byte eviction-history records. Binary-search exact/N−1 caller limits measure 90,410 staged bytes for the warm root hit and 107,378 for the warm substitution hit, versus 90,298 and 107,266 for session-only hits. These peaks include graph payload, index backing, held key buffers, prior probes and output reservations. Admission checks the 6,837-byte logical substitution reference (a 112-byte entry and 6,725-byte statement) at exact output. Its empty-index physical backing is 6,933 bytes: a 96-byte index header, 112-byte slot and 6,725-byte key. Staged and payload limits pin 6,933 with adjacent one-below refusals. A box admission with one eviction has 6,305 incoming logical bytes but a 13,470-byte physical staged peak: 96-byte index header, 112-byte old slot, 6,845-byte old key, 6,193-byte incoming key and 224-byte replacement slot backing. After growth, 13,374 physical bytes remain, including one 16-byte history slot; 13,469 staged and 13,373 payload refuse. Each committed history record is 16 retained bytes, so its live warm residence after replacement is exactly 6,321 bytes; the root reference removal records 6,957 logical recovered bytes. The live-byte ledger subtracts removed entry headers, but ``Vec::remove`` can retain their slot capacity: the cumulative difference from physically freed header capacity is bounded by ``history_len * size_of::<WarmEntry>()``; key allocations are dropped, and ``release`` drops the entire vector. The root hit's 143,561 is 102 discovery and 143,459 scope/key construction; authentication and hit copying add no Work. The substitution hit's 169,428 includes 7,184 discovery, 148,171 scope, 14,072 root-proof copies and one owner registration; proof encoding, probes, authentication and hit copying add no further Work. The named tests check warm-before-session precedence, release authority, oldest eviction, proposal rollback, locality and exact Work neighbors (`test:unit:exact-cache-warm-before-store-and-eviction`), (`test:unit:exact-cache-warm-release-authority`), (`test:unit:exact-cache-warm-proposal-rollback`), (`test:unit:exact-cache-warm-byte-work-neighbors`).

For the mapped-cover fixture, warm indexed substitution consumes 169,428 Work: 7,184 discovery for the original closure and borrowed authenticated root transcript; 148,171 for substitution scope; 7,036 each for `certificate` and `to_bytes` copies of the root wire; and one owner registration visit. Discovery owns proof encoding, both probes and selected hit copying; authentication retains its ordinary graph charges. The parts sum to 169,428 and contain no derivation or checker charge. The root entry uses 6,949 session bytes, equal to a 104-byte entry header plus its 6,845-byte statement. Adding the substitution entry's 104-byte header and 6,725-byte statement adds 6,829 bytes, yielding 13,778 session bytes.

The first warm-indexed substitution pin is 205,024 Work; the two eight-byte probe pointers remain storage evidence but add no separate local Work. The number of examined candidates adds none. The one-eviction staged boundary is 13,470 bytes: the old 96-byte header, 112-byte slot and 6,845-byte key coexist with one 6,193-byte incoming key and 224 bytes of replacement slot backing, five counted storage events. Its logical retained account is 6,321 bytes, while the physical after-growth payload boundary is 13,374 bytes from the same header, two slots, two keys and one 16-byte history slot. The empty-index staged and payload boundaries are 6,933 bytes: one 96-byte index header joins the 112-byte slot and 6,725-byte key. Ordinary Box/MappedCover construction costs 151,982/169,428 Work with 1+N+I+B+P tariffs 7,154/7,184; fresh replay costs 329,864/348,374 Work with 1+N+I+B+W tariffs 13,363/13,925, where W is the supplied certificate length. Their ordinary staged peaks are 27,279/30,648 bytes for construction and 49,167/52,536 for replay. The 294,630 root cold, 143,561 root hit and 169,428 substitution hit Work pins remain separate measurements. A session hit admitted to a supplied warm index costs 143,663 Work for root and 176,612 for substitution.

The composed staged-hit ledger is 90,410 bytes for warm root, 90,298 for session root, 107,378 for warm substitution and 107,266 for session substitution. The source inventory counts one 52,296-byte graph payload, of which 36,946 judgment bytes are already registered on a checked ledger; one 13,834-byte session backing and, on warm routes, one 13,890-byte warm backing; one 6,864-byte substitution scope, one 7,036-byte root-wire copy and one 26,948-byte proof key while held; and one bounded probe backing per reached index. Each boundary is the maximum of its actual key, probe, authentication and copy phases, so these live items are counted at the phases where they overlap. The warm and session readings differ by 112 bytes in each family. Candidate count changes retained probe bytes, not Work.

Cold indexed publication has exact staged pins of 76,580 bytes for root (`test:unit:lc-root-indexed-publication-storage-peak`) and 127,695 bytes for substitution (`test:unit:lc-substitution-indexed-publication-storage-peak`). Each is one fresh-fixture publication with sixteen unrelated entries in each of two indexes and an adjacent one-below `StagedPayloadBytes` refusal. The root window holds the graph and its new proof, the session and warm index backings, two proposal key copies, the request statement key, thirty-two ordered probe records and the receipt allocation. The substitution window additionally holds the already checked root proof, the source scope, copied root wire and encoded proof key. Index slots and key backing belong to their respective index owners; graph proof payload belongs to the CAS graph owner; the temporary keys, probe vectors and eventual receipt Arc belong to the preparing call. Shared graph proof bytes are not charged a second time through index entries.

Separate Work stops before substitution publication pin key-phase staged ceilings (`test:unit:lc-substitution-indexed-key-storage-peaks`): 55,435 bytes after source-scope construction with sixteen unrelated entries in each index, 72,067 after the root-proof copy with sixty-four per index, and 92,971 during proof-key encoding and probes with sixty-four per index. Each has a one-below staged refusal and the next Work charge as its exact-limit stop. The sixty-four-entry fixture adds 48×104+24×1+24×256=11,160 bytes of session slots and keys, and 48×112+16×(1+2+3)=5,472 bytes of warm slots and keys relative to its sixteen-entry fixture. The copy-phase maximum includes both contributions, 16,632 bytes; the encoding/probe maximum is 23,588 graph bytes, 22,327 bytes of both indexes, 40,848 key-buffer bytes and 6,208 probe-trace bytes. These are measured phase maxima, not entry-count Work tariffs.

**Theorem (Finite affine LC timing fibre)** · `thm:cas:lc-affine-fibre-timing`

Formal schema `lc-affine-fibre`, version 1. For the complete ordered original timing inventory and one checked integer-lift branch, the exact rate/initial-phase image is the finite polygon obtained by eliminating every independent timestamp. Empty, point, segment and polygon incidences are exhaustive; every projected point restores every original timestamp in its own nonempty interval intersection. Required premises: Positive bounded rate, bounded closed initial phase, closed finite timestamp and phase supports, an independently checked complete integer lift interval per observation, exact pi authority, all original affine rows, exhaustive pair intersections, feasibility, duplicate and edge incidence. A changed source version requires a new live stratum check; this receipt does not close a whole-branch union or a native enclosure by itself. Standing: Lemma; instances are CAS-checked.

**Theorem (Finite joint timing, common-clock and common-phase LC fibre)** · `thm:cas:lc-affine-fibre-timing-clock-phase`

Formal schema `lc-affine-fibre-timing-clock-phase`, version 1. For a complete ordered original timing, common-clock and common-phase inventory and one checked integer-lift branch, the exact affine fibre with one timestamp-error coordinate per observation has exhaustive finite vertex and edge incidence; every point jointly restores the clock offset, physical initial phase, every timestamp error, every physical timestamp and both phase layers. Required premises: Positive bounded rate, closed bounded initial, clock and phase-offset supports, every original reported time, independent timestamp-error interval, physical timestamp and measured/physical phase declaration, complete finite turn domain per observation, exact pi authority, every affine row, exhaustive independent-row intersections, active rows, independently reconstructed edges and ordered exact sign stratum. Current source versions require a live check; no whole-family union or native enclosure is established. Standing: Lemma; instances are CAS-checked.

**Theorem (Exact LC future-ray extrema)** · `thm:cas:lc-future-ray`

Formal schema `lc-future-ray`, version 1. For a nonempty complete admitted affine fibre and a checked rational reference after its observation window, the exact projected polygon and four inequalities at every vertex certify one lower and one upper affine line over the whole declared future ray; interpolation of their original lifted vertices realizes every intervening phase value. A complete gauge-equivalent union has the same wrapped image. Required premises: One checked timing, clock-phase or timing-clock-phase original certificate for plain actual time, or clock-phase/timing-clock-phase for narrow reported time; all original measured and physical strips in narrow form; exact pi authority, complete finite lift domains, rational reference at or after the safe reference and strictly after the observation window, all projected source vertices and their convex hull, four exact signed ray differences per vertex, positive rate, and verified bidirectional full-turn maps for every branch in a complete union. Changed originals and reference require a fresh exact check; broad, non-equivalent unions and native enclosure remain outside this lemma. Standing: Lemma; instances are CAS-checked.

**Theorem (Checked LC future fibre map)** · `thm:cas:lc-future-fibre-map`

Formal schema `lc-future-fibre-map`, version 1. One checked whole-domain map from an independently expected original LC source cell into a checker-rebuilt future fibre, or a separately checked total time-independent lifting back to that cell, preserves the future phase on the stated ray. Neither direction asserts a witness or the opposite direction. Required premises: Authenticated revision-one future-ray source and its original request; complete independently supplied graph root and ordered source associations; checked guarded-domain inclusion and definedness; every substituted target predicate through an explicit closed occurrence path; exact scoped phase identity and positive-rate premise; for a lifting, every root residual and nonzero guard. An invertible claim additionally requires both checked directions and both component compositions. Standing: Lemma; instances are CAS-checked.

**Theorem (Complete LC future union)** · `thm:cas:lc-future-union`

Formal schema `lc-future-union`, version 1. The complete original root is covered by its ordered checked future children through authenticated forward maps. Physical lifting and finite or whole-ray conclusions require their separate checked premises. Required premises: Original question and source scope, complete ordered cover, independently checked child future rays, typed original-to-child maps and selector facts; stronger conclusions require exact lifting, finite-face, gap or tail evidence. Standing: Lemma; instances are CAS-checked.

A checked constructor accepts typed original, child, bridge and cover evidence and issues a graph-owned `NRZLFU01` inventory receipt. Checked child retention, typed Forward and Lifting bridge proposals with canonical transcripts and ordered references, and the checked relative selector partition certificate are public evidence routes. Export remains bounded by staged and output byte limits; receiving-store replay compares an independently supplied complete claim before publication. A private checker joins the checked inventory, every required source Lift, finite all-face coverage and one lifted growing tail into physical Full on the requested ray. The receipt alone asserts inventory, not physical Full. A relative-period law, descriptor binding and live publication remain open.

**Theorem (Finite common-clock and common-phase LC fibre)** · `thm:cas:lc-affine-fibre-clock-phase`

Formal schema `lc-affine-fibre-clock-phase`, version 1. For one complete ordered original common-clock and common-phase inventory and one checked integer-lift branch, the exact four-coordinate affine fibre has the exhaustive finite vertex and edge incidence returned by the checker; every point restores the common clock offset, physical initial phase and both phase layers for every observation. Required premises: Positive bounded rate, closed bounded initial, clock and phase-offset supports, every original reported time and physical timestamp declaration, both measured and physical phase declarations, one shared complete integer-turn domain per observation, exact pi authority, all affine rows, exhaustive feasible four-row intersections, active rows, independent edge incidence and ordered original sign stratum. Changed source versions require a fresh live check; the receipt does not close a whole-family union or a native enclosure. Standing: Lemma; instances are CAS-checked.

**Theorem (Conditional positive LC root composition)** · `thm:cas:lc-positive-root-composition`

Formal schema `lc-positive-root-composition`, version 1. Under the complete original context and conditional premises, the ordered positive product, its original strict-real square root and reciprocal satisfy the retained root and reciprocal brackets and reverse polynomial. Required premises: Original `DomainGuard` and Boolean constraints; `StrictSign` for L, C, product lower and root lower endpoints; ordered square and inverse endpoint inequalities; three native total Enclosure obligations and reciprocal `LocalOperation` interpretation. Standing: Lemma; instances are CAS-checked.

This theorem asserts a universal conditional implication, not feasibility, a ground bound, native execution or physical-kind correspondence.

**Rule (LC root registered receipt and replay)** · `rule:cas:lc-positive-root-receipt`

`enclosure::lc_root::Request` preserves every ordered input and constraint, including unused and repeated positions, the exact conditional context, selected L/C positions, six distinct endpoint parameters and ordered Product/strict-real half-power/reciprocal/reverse-polynomial targets. Construction calls the independent checker before retaining a complete anonymous judgment and its original dependency edges. A sealed receipt borrows its request only through the authenticated original CAS. Portable certificates pin the schema and version, canonical original syntax, quantifier order, every predicate, native obligation and reviewed expansion tag. Receiving-store replay authenticates the expected original handles, reconstructs their complete scope and checks the decoded claim without calling the producer. Unknown versions and other receipt categories refuse; neither a sensitivity, witness nor `RootGrid` result can supply this conditional family law.

The positive product gives a unique positive strict-real root. Squared endpoint inequalities on the nonnegative half-line bracket that root; in particular the upper root endpoint is strictly positive by derivation. Reciprocal order reversal is therefore defined, and transitivity with the supplied outer reciprocal bounds gives the final bracket. The reverse polynomial is retained alongside positivity and never replaces the original root. The fixed expansion tags identify this reviewed argument; they are not a general inference calculus.

Construction and replay use one cumulative caller ledger, reserve the shared original graph once, and publish only after all checks and storage preflights. Refusal preserves spent Work without a partial judgment. Ordinary repeated admission independently checks the law; the optional caller-held exact session can authenticate the retained graph judgment without repeated derivation. Construction and fresh-store replay are (`test:unit:lc-root-registered-replay`), wrong-root/sign/order/weak-premise and receipt-category controls are (`test:unit:lc-root-registered-mutations`), original owner and expression controls are (`test:unit:lc-root-registered-originals`), and full construction/replay Work and staged-byte neighbours are (`test:unit:lc-root-registered-boundaries`). Bindings correspondence and numerical publication remain outside this CAS receipt.
