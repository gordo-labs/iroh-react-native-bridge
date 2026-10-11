# Changelog

This project follows semantic versioning after 1.0. During 0.x, minor and patch
versions may still include API or packaging changes.

## Unreleased

- Added `peerPath({ nodeId, alpn })`: the live network path of the cached session to a peer (`direct`, `relay`,
  `mixed` or `none`), the path carrying data now (`selected`), and the relay URL. It reads a QUIC snapshot, never dials,
  never rejects. Needs the native libraries rebuilt (`npm run ubrn:ios`, `npm run ubrn:android`): the generated bindings
  add a new UniFFI export and checksum.

## 0.3.0 (2026-10-11)

Source release on `main`. npm still serves `0.2.0` until the `Publish npm package` workflow runs
(it builds the iOS xcframework and Android `.so` files and publishes from `main`).


- Added `relayUrls` to `start()` (native `start_with_options`): custom relay
  servers only (up to 8, `https`/`http`) or `[]` to disable relays. Omitting it
  keeps the default relays; the `start` ABI and checksum are unchanged.
- Added `secretKey` to `start()` (stable endpoint id across restarts) and
  `nodeIdHex()`.
- Added `startTcpForwarder()`: a loopback TCP listener that forwards each accepted
  connection over its own bidirectional QUIC stream on the shared peer session,
  with an optional per-stream preamble, single-flight session dial and
  throughput counters (`stats()`). Bytes are pumped natively; nothing crosses the
  JavaScript bridge. `bridge.stop()` also stops every forwarder.
- Forwarder: a connection is released as soon as the peer finishes its response, also when the local HTTP client
  keeps its write half open (keep-alive pools). Before, both halves had to close and finished exchanges stayed
  counted as active. Needs the native libraries rebuilt (`npm run ubrn:ios`, `npm run ubrn:android`).
- Added `dialDiagnostics({ relayUrl })`: when a dial times out it reports whether the endpoint reached a home relay,
  its own address families, and whether the peer's relay host resolves and accepts TCP from this network. Async on
  the native side (it takes seconds and must not hold the JavaScript thread). Never rejects.
- `check-release-package` now fails if the iOS xcframework or Android jniLibs
  are missing UniFFI symbols that the generated C++ bindings export, so a
  host-only `ubrn:generate` cannot ship against a stale `libiroh_mobile_bridge`.
- Added `connectTarget()` and `openTargetSession()` with a typed union for
  official Iroh `EndpointTicket` strings and explicit endpoint addresses.
- Added deterministic `IrohBridgeError.code` values while preserving the
  existing human-readable error messages and `Error` compatibility.
- Reject invalid addresses, ambiguous typed targets, address-less tickets, and
  legacy JSON tickets whose endpoint id differs from the requested peer.
- Legacy `connect()` / `openSession()` remain available and accept their
  existing valid address-hint forms.
- Added official `iroh-tickets` parsing and regenerated host TS/C++/JS bindings.
- Hardened `npm run ubrn:generate` so it rebuilds the host Rust library and
  derives generated bindings from the current ABI instead of stale artifacts.

## 0.2.0

- Reuse one QUIC session per peer and ALPN while opening an independent
  bidirectional stream for every `connect()` call.
- Added the `openSession()` / `openStream()` JavaScript ownership API without
  breaking the original `connect()` API.
- Added bounded native send and receive queues, receive-side QUIC backpressure,
  ordered asynchronous JS sends, deterministic stream cancellation, and
  multicast message listeners.
- Added session cache eviction and automatic redial when a cached QUIC session
  has closed.
- Added public open-source documentation, support policy, security policy,
  roadmap, and GitHub contribution templates.
- Added CI gates for Rust formatting, Clippy, tests, JavaScript package tests,
  dependency audit, generic-scope validation, and tracked-file safety.
- Added release validation for npm/Cargo version parity and required iOS and
  Android native artifacts.
- Added npm provenance/public-access metadata and a maintainer release procedure.
- Added the missing Android Gradle Plugin 7.3+ manifest to the package allowlist.
- Merged release candidate to public `main` via
  [PR #1](https://github.com/gordo-labs/iroh-react-native-bridge/pull/1)
  (2026-07-23). Published to npm on 2026-08-06:
  https://www.npmjs.com/package/@gordo-labs/react-native-iroh

## 0.1.2

- Enabled Iroh `RelayMode::Default` on endpoint start so dials work off-LAN
  (previously `presets::Minimal` left relays disabled; only same-LAN direct
  addrs succeeded).
- Regenerated Android `jniLibs` and iOS xcframework with the relay fix.
- Added `scripts/with-native-build-env.mjs` so `ubrn:android` / `ubrn:ios`
  force rustup (not Homebrew rust) and auto-detect Android NDK.

## 0.1.1

- Added generated React Native bridge packaging for iOS and Android.
- Included native iOS and Android binary artifacts in the npm package.
- Added Android JNI context initialization before Iroh endpoint startup.
- Improved native bridge resolution across Android and iOS module names.
- Rejected unusable display-only Iroh hints before dialing.
- Preserved native runtime errors for app-level diagnostics.

## 0.1.0

- Initial npm package implementation.
- Minimal Iroh endpoint lifecycle and framed connection API.
