# Deck widgets workflow

- The repository is a Cargo workspace of two widgets, `cestmir-strakaty` and `cestmir-a-daniela`, each a Rust cdylib
  with its `manifest.json` beside its `Cargo.toml`. A widget is a `const ChannelConfig` and the six hooks forwarded to
  `deck-youtube-atom`'s `Channel`; how the card reads the feed and draws belongs in the library, not here.
- The library is a Git dependency by tag in the root `Cargo.toml`. Moving to a new tag also renames and refreshes its
  `outputHashes` entry in `nix/widgets.nix` and releases both widgets (see the README).
- The SDK is a Git dependency on bmc-main's `bmcpkgs/stable-26.11` branch. The flake input must point at the same
  revision as `Cargo.lock`; `scripts/package.py` refuses to package otherwise.
- Check with `nix flake check` or `./scripts/check.sh`, whose tests take the runner from `BMC_WASM_TEST_RUNNER` (see
  the README).
- Tests are `#[wasm_test]` (`use bmc_wasm_sdk::wasm_test;`), never a plain `#[test]`, which the wasm test runner does
  not see.
- Each crate's fuel test runs the library's probe on its `CONFIG` in the release build. `scripts/fuel.sh` fails unless
  it passes in every crate, so a new crate raises the count there and joins `widgets` in `nix/widgets.nix`.
- `scripts/package.py` is the one packaging path; it follows upstream's `docs/uploading-wasm-widgets.md` and uses the
  launcher template verbatim. `scripts/publish-index.sh` turns the packaged NARs into one package server: index,
  narinfos and `nix-cache-info` beside them. The store paths are content-addressed, so the narinfos carry no signature.
- Increase a widget's version for every delivered update while keeping its UID stable.
- Capture fixtures are made up. Real feeds, titles and pictures stay in `.local/`, out of Git.
- The only YouTube source is the Atom feed; never read YouTube's HTML pages.
- The `nix build .#captures` captures render the packaged widgets through software GL. They do not verify GPU output
  or installation on a physical Deck.
