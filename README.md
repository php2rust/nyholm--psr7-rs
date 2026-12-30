<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# nyholm--psr7-rs

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of [nyholm/psr7](https://github.com/Nyholm/psr7) 1.8.3, a small PSR-7 implementation with its PSR-17 factory, which symfony/http-client's `Psr18Client` and `HttplugClient` and their tests use. It builds on [php-fig--http-message-rs](https://github.com/php2rust/php-fig--http-message-rs) and [php-fig--http-factory-rs](https://github.com/php2rust/php-fig--http-factory-rs). The upstream revision is pinned in `parity/packages.tsv`; the [crate README](crates/psr7/README.md) lists its contract and status.

The differences from PHP, with their reasons and tests, are in
[docs/differences.md](docs/differences.md).

## Checks

There is no hosted CI. Run every gate locally, from any directory:

```sh
python scripts/port_check.py
```

It runs `cargo +nightly fmt --check` (rustfmt.toml has nightly-only options),
clippy with `-D warnings` (the workspace has no optional features, so
this covers `--all-features`), `cargo test --workspace --all-features`,
the script tests and the sources, parity and classes checks.
It reuses `dev_check.py full`, which runs the same with
the pinned toolchain's `cargo fmt`. Every check runs even after a
failure; the failures are listed at the end.

Not affiliated with or endorsed by Tobias Nyholm or PHP-FIG. See LICENSE and LICENSE-UPSTREAM for copyright and license notices.

