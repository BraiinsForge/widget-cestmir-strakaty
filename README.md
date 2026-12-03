# Čestmír Strakatý widgets

Two Braiins Deck widgets with the latest uploads of Čestmír Strakatý's YouTube channel, read from its public Atom feed.
Each is a fixed configuration of [deck-youtube-atom](https://github.com/BraiinsForge/deck-youtube-atom) `v0.1.0`:

- `cestmir-strakaty`: Čestmír Strakatý's latest videos, without the Čestmír & Daniela episodes
- `cestmir-a-daniela`: the latest episodes of Čestmír & Daniela, from their playlist on Čestmír Strakatý's channel

| Widget              | Deck package                  | Widget UID                             |
| ------------------- | ----------------------------- | -------------------------------------- |
| `cestmir-strakaty`  | `widget-jj_cestmir-strakaty`  | `981cbb32-b9d9-4f2b-9977-cc4deb27d992` |
| `cestmir-a-daniela` | `widget-jj_cestmir-a-daniela` | `2a755411-8c05-42ce-ab9f-96fc9b5dc262` |

The maintainer `jj` is set in each crate's `packaging.json`. The channel, the playlist, the picture and the social
handles are fixed in each crate's `src/lib.rs`; the settings are how many videos take turns, the seconds per video, and
whether views and likes show.

## Install

- release: the `.nar` files from the [`latest` release](../../releases/tag/latest), rebuilt from every `master` commit
- branch or pull request: the `widget-cestmir-strakaty` artifact of its run on the [Actions](../../actions) page
- on the Deck: **Display Widgets → Install Widget**, then pick the file
- package server: the `latest` release is also a package index and Nix binary cache holding both widgets.
  As root on the Deck, register it once; the widgets then appear among the installable widgets,
  and upgrades come with each release:

  ```sh
  base=https://github.com/BraiinsForge/widget-cestmir-strakaty/releases/download/latest
  key=downloads.braiinsforge.com-1:4XDOIc61MHtHeIOVrgNOfgzZHt4RCPfqWGDt5PwsLeU=
  bmc-nix-cli register-server --id widget-cestmir-strakaty --optional \
    --index-url $base/nix-package-index.v1.json --index-public-key $key \
    --cache-url $base --cache-public-key $key
  ```

  The store paths are content-addressed, so Nix checks them against their own hashes and needs no key.
  The command requires one with `--cache-url`; the Deck's own key adds no trust.

## Build

The widgets build against the [Deck widget SDK](https://github.com/BraiinsForge/bmc-main) of the 26.11 release
(`bmcpkgs/stable-26.11`, at the revision `Cargo.lock` records) and the library at the tag the root `Cargo.toml` names.

```sh
nix build .#nar       # cestmir-strakaty-<version>.nar, cestmir-a-daniela-<version>.nar and their .nar.json
nix build .#captures  # PNG captures of both widgets on every supported target
nix flake check       # formatting, Clippy, tests (the fuel tests in release), the NARs and the captures
```

Without Nix, `scripts/check.sh` runs formatting, Clippy and the tests, then the fuel tests in release through
`scripts/fuel.sh`. The tests are `#[wasm_test]`s and run under bmc-main's wasm test runner, which `check.sh` takes from
`BMC_WASM_TEST_RUNNER`: build it with `nix build .#wasm-test-runner` (`result/bin/wasm-test`); `nix develop` sets it.

Each crate's fuel test runs the library's probe on its own configuration and fails when a callback the costliest feed
causes takes more than 15 000 000 fuel. CI also runs the tests with the `bmc-main` input overridden to `master`, so a
host change that costs more fuel shows before a release carries it.

## Updating

The SDK:

1. change the branch in `Cargo.toml` and `flake.nix` if needed
2. `cargo update -p bmc-wasm-sdk` and `nix flake update bmc-main`

Packaging fails while the two locks name different revisions.

The library, when it tags a new release:

1. change the `tag` of `deck-youtube-atom` in the root `Cargo.toml` and run `cargo update -p deck-youtube-atom`
2. in `nix/widgets.nix`, rename the `deck-youtube-atom-<version>` entry of `outputHashes`, set it to `lib.fakeHash`,
   build once and paste the `got:` hash
3. release both widgets, as below

## Releasing an update

1. raise `version` in both crates' `manifest.json` and `Cargo.toml`
2. keep the `uid`s: they are the 0.2 widgets', so a Deck upgrades them in place
3. merge to `master`; CI publishes the build

## Captures

- each crate's `capture/` drives bmc-main's `wasm-capture`
- the feeds, the thumbnail and the channel picture there are made up; `capture/source.json` gives the crate's channel,
  playlist and picture address, the addresses the fixtures answer
- regenerate a crate's three fixtures:

  ```bash
  crate=cestmir-strakaty; c=$crate/capture
  python3 scripts/capture-fixture.py $crate --out $c/fixtures/feed-v1.jsonl.gz
  python3 scripts/capture-fixture.py $crate --next-feed $c/feed-next.xml --out $c/fixtures/new-video-v1.jsonl.gz
  python3 scripts/capture-fixture.py $crate --feed $c/feed-long.xml --out $c/fixtures/long-feed-v1.jsonl.gz
  ```

- captures render through software GL, so they verify neither a physical Deck nor its GPU

## License

GPL-3.0-or-later, see [`COPYING`](COPYING).
