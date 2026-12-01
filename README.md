# kscope

**A fast, read-only Kubernetes TUI: browse any resource, then read its logs, metrics, events and YAML, on one cluster or a whole fleet at once.**

[![CI](https://github.com/hknerts/kscope/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/hknerts/kscope/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/hknerts/kscope?logo=github&color=blue)](https://github.com/hknerts/kscope/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![MSRV](https://img.shields.io/badge/rustc-1.89%2B-orange.svg)](https://www.rust-lang.org)

kscope only ever does `get`, `list` and `watch`. No edit, scale, delete or exec:
safe to hand to anyone with a view-only token.

![kscope](assets/banner.png)

## Install

```sh
cargo install --locked --git https://github.com/hknerts/kscope
nix run github:hknerts/kscope
docker run --rm -it -v ~/.kube:/home/nonroot/.kube:ro ghcr.io/hknerts/kscope:latest
```

Prebuilt binaries for Linux, macOS and Windows are on the
[releases page](https://github.com/hknerts/kscope/releases/latest).
After that, `kscope update` fetches the latest release in place, checksum
verified, no build (`--check` only looks).

## Use

```sh
kscope                 # current context and namespace
kscope -n shop         # one namespace (-A for all)
kscope -u stg          # every staging cluster, listed as one
kscope get pods -u prod   # kubectl-style output, no TUI
```

| Key | Does |
| --- | --- |
| `:` | pick a resource type (`:po`, `:deploy`, CRDs too) |
| `Enter` / `m` / `e` / `d` | open logs / metrics / events / YAML |
| `/` `!` `S` | filter, only problems, sort |
| `y` | copy the YAML, or the log lines on screen, to the clipboard |
| `M` | mouse: scroll with the wheel, or select text |
| `Esc` `?` `q` | back, all keys, quit |

**Copying text:** inside an open object the mouse belongs to your terminal, so
you can select text directly; the object fills the width with no borders
beside it, so a selection is only the text. `y` copies the whole YAML in one
go and works over ssh (OSC 52; in tmux set `set -g set-clipboard on`).

## Fleets

`-u` takes a word, a glob or a fleet name. `stg` and `prod` are built in; add
your own in the config file or with `KSCOPE_FLEET_<NAME>="glob,glob"`.
A fleet lists every member side by side, merges a workload's logs from all of
them, and `a` shows the drift between clusters.

## Configure

Zero config needed. To customise, see [`examples/config.toml`](examples/config.toml)
(`~/.config/kscope/config.toml` on Linux,
`~/Library/Application Support/io.kscope.kscope/config.toml` on macOS).
Metrics need [metrics-server](https://github.com/kubernetes-sigs/metrics-server).

## More

* [Guide](docs/GUIDE.md): every key, flag, fleet rule, config option and the RBAC role
* [Contributing](CONTRIBUTING.md): `make dev-up` starts four local kind clusters to hack on
* [Architecture](docs/ARCHITECTURE.md)

MIT licensed.
