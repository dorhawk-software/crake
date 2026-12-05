# ipstack from its main branch, for Crake, until 1.0.2

Vendored from github.com/narrowlink/ipstack at commit
1aa64c27e27676ed07d1373c1d46f9b11261650e (2026-11-19; Apache-2.0, see
LICENSE), and used through `[patch.crates-io]` in the workspace
`Cargo.toml`. `src/` is upstream's as it is; nothing in it is Crake's.

Why: ipstack 1.0.1 (July 2026, the newest release on 2026-12-05) doesn't
carry a half-close. When an app on Crake's device sent its FIN, ipstack
answered with its own at once and took nothing more from the far end, and
a segment carrying data and FIN together was dropped whole. So an app
that sends its request, closes its side and then reads the answer
(`nc -N`, some HTTP/1.0 clients) got nothing through a container or VM
tunnel. Upstream fixed both in November (#126, #127, with more TCP fixes
after them) but hasn't released them. craked's tests
`the_answer_comes_after_the_app_closed_its_side` and
`a_request_that_carries_the_fin_is_answered` (tests/link_engine.rs) fail
with 1.0.1 and pass with this copy. Decided with the user, 2026-12-05.

What differs from upstream's tree: `Cargo.toml` keeps only the package
and its dependencies (upstream's is `Cargo.toml.orig`): its
dev-dependencies, profiles and `build.rs` serve its own examples (the
build script copies a Wintun DLL for them) and don't apply to a
dependency. The examples, scripts and benches aren't copied.

When ipstack 1.0.2 (or later) is on crates.io: craked asks for
`1.0.2-dev`, which the release satisfies, so delete this folder and its
`[patch]` line, run `cargo update -p ipstack`, and the engine tests say
whether the release has the fixes. Until then
`scripts/check-ipstack-vendor.sh` (run by the lint gate) fails if Cargo
stopped using this copy: a `[patch]` that no longer matches is only a
Cargo warning.
