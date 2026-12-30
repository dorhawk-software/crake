# Restoring route changes safely

Proposal for review · 24 December 2026 · requested by the maintainer.
This is separate from the v0.22.5 containment patch. No platform has
passed the native acceptance tests below.

## What a successful change means

For each destination the kernel may deliver traffic through the current
authorized tunnel, or drop it. During replacement the old tunnel may
continue until the switch. Once the new owner is committed only that
tunnel may carry traffic. Loss of either device, cancellation, reboot or
an expired rule must never turn protected intent into permission to use
the default route. A blocked host must be visible and recoverable without
changing unrelated hosts.

This requires a product decision: should a transferred host stay protected
when its tunnel is off or its learned lifetime expires? I recommend yes,
with a separate explicit action to allow direct traffic. Explain this
before the first switch. Apply the same rule to Forget, Forget all,
unpinning, deleting a tunnel and uninstalling. A switch cannot safely
inherit automatic expiry to direct. Leave ordinary learning unchanged
outside the protected address set.

## Keep enforcement independent of the daemon

Keep a persistent per-address egress restriction for the entire protected
lifetime. Only a verified tunnel instance may pass. During a transition
replace its permission with deny-all for the exact batch. Check enforcement
before touching routes. A second temporary guard followed by another
unconditional deletion has the same final race as a single guard.
Never use an after-the-fact route lookup as proof of continuous protection.

Use stable, non-reused tunnel IDs plus configuration revisions that include
the effective external profile and policy. Bind a tunnel instance to the
live device lifetime, not a display name, mutable interface alias or
reusable index alone. If a backend cannot invalidate permission before
device reuse, retain deny-all or refuse the feature. Resolve overlapping
host, prefix, DNS, IPv4-mapped and IPv6 claims before granting a change.
Reject unsupported paths, including forwarding or containers where
coverage is incomplete. Protect bypasses such as existing flows, bound
sockets and packets reinjected after initial classification.

## Authority and durable state

Keep existing read methods and historical logs. Negotiate per-operation
capabilities. Old mutable methods return an explicit refusal. New requests
present an opaque, short-lived, single-use daemon grant bound to the
authorized principal, action, canonical address set, both instances,
policy revision and owner revision. Recheck under lock. Consume against
the expected revision atomically. Duplicate request IDs return the
recorded outcome without reapplying effects. Restart invalidates open
grants. Switch back requires a fresh reversal grant. Undo to direct requires
separate explicit confirmation of the exact current addresses.

Store owners, generations, transaction phase, desired filter state, result
and audit event together in one local transactional database. Require
durable commits and tested crash recovery. Keep logs as projections so
clearing them cannot erase intent. Refuse changes on unknown schema,
corruption or storage failure. Never interpret missing state as direct.
Keep an independently bootable deny policy; database recovery alone is
too late for packets sent before service startup.

1. Serialize overlapping batches in canonical address order. Validate
   grants, existing ownership, gateways, policy and observed kernel state.
   Persist prepared intent while the source restriction remains active.
2. Install and confirm per-batch deny. Replace routes, inspect effective
   route selection and stale alternatives, and revalidate the destination.
   Failures before commitment restore the original owner only after
   verification. Any uncertainty leaves the affected batch denied.
3. Durably commit the new owner and pending activation. Replace deny with
   the destination-only restriction, verify the live instance and effective
   route, then persist completion before success. Never drop the enduring
   restriction as part of completion.
4. For explicitly authorized direct traffic, persist authorization before
   changing enforcement. Verify absence of conflicting ownership and
   effective egress. Report uncertain results accurately if a reply is
   lost. A reversal or failed recovery may never enter this branch.
5. A daemon-owned worker finishes despite client cancellation. Fence
   stale workers and late OS effects with monotonically increasing
   revisions. If the OS cannot reject late commands, use a single
   supervised writer and prove obsolete helpers cannot survive takeover.
   Timeouts mean unknown effects. Reconcile under deny before proceeding.

## Recovery and intervention

Before normal cleanup, reconcile saved intent with independently enumerated
owned filters and devices. Quarantine orphan, conflicted and incomplete
batches. Never flush a whole shared table to fix one batch. Validate the
original configuration and policy before automatic reconnect. A replacement
with the same name is a new tunnel. Keep unaffected operations available
when a single owner disappears. If global state cannot be trusted, report
the service-wide fault and keep boot protection active.

Expose a persistent status list outside the clearable log. Distinguish
“blocked”, “protection unconfirmed — stop using these addresses” and
“restored”. Include affected addresses, original owner, time and next
step. Respect discreet and silent notifications. Offer retry, restoration
of the original configuration, or an explicitly authorized reassignment
under deny to another eligible tunnel. Require administrator intervention
for managed policy. If no tunnel is available, retain the block. Reject
stale recovery commands after every state change.

## Platform feasibility and release gates

| Backend | Candidate mechanism | Must establish before enabling |
|---|---|---|
| Linux | Atomic nftables updates, policy routing with terminal unreachable fallback, durable pre-network deny | Correct final egress after marking, rerouting and NFQUEUE; no escape through higher-priority rules, forwarding, reloads or ifindex reuse. |
| macOS | Evaluate a supported Network Extension enforcement provider; assess PF only where anchor order, state and persistence can be guaranteed | Cover existing PF states, quick rules, skipped interfaces, scoped routes, utun reuse, sleep and pre-login traffic. Installation and entitlement requirements need review. |
| Windows | Evaluate persistent and boot-time WFP filters with interface-bound enforcement and reauthorization | Cover established flows, interface LUID changes, compartments, policy merging, BFE restart and boot. Establish whether a signed callout is required. |

First prove each platform can keep a single address denied through device
loss and reboot. Next prove tunnel-only permission through device reuse.
Only then implement the transaction and recovery UI. Keep each unsupported
capability disabled independently. A passing command double is insufficient.

After separate authorization, use disposable isolated native machines.
Capture both tunnel links and direct egress continuously, including boot.
Use tagged synthetic IPv4/IPv6 TCP and UDP traffic, old sockets and new
connections. Inject failures before and after each persistence and
kernel effect, cancellation, delayed completions, full disk, restart,
power loss, configuration replacement and policy changes. Replay the
original 170 and extended 218 coordinates, plus concurrent disjoint and
overlapping batches. Require zero unauthorized packets, no false success,
agreement of durable state and actual routes, unrelated traffic continuity,
and recovery instructions that work. Preserve captures, event order,
platform versions and negative controls. Obtain independent review before
enabling a platform. Rollback to older software must retain protection or
refuse downgrade until protected hosts are explicitly resolved.
