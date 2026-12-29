# Checkflow

**One command runs your project's checklist.** Put your test, lint, and format
commands in `.checkflow/config.json`. Run them the same way locally and in CI.

Existing projects can keep using `project-check` and `.project-checks.json`.
Checkflow looks first for `.githooks/checks/config.json`, then
`.husky/checks/config.json`, then `.checkflow/config.json`,
then the legacy file. Keep one configuration per project. An invalid file
blocks the run. All paths and commands remain relative to the project root.
To enable this repository’s native pre-commit hook, run `git config core.hooksPath .githooks`.

## Quick start

From the root of a project with a `.checkflow/config.json`:

```sh
checkflow fast --plan   # See what would run and which tools are missing.
checkflow fast          # Run the checks and see what passed or failed.
checkflow fast --summary # Give an agent compact JSON with failure excerpts.
```

Already have Nix with flakes enabled, but not the runner? Use
`nix run github:timfewi/checkflow -- fast --plan`.

- [Guide](./docs/guide.md) — set up your first check and use it in CI.
- [Before installation](./docs/guide.md#check-lockfiles-before-installing) — check locked versions against a local OSV database.
- [Automatic Bun checks](./docs/guide.md#automatic-bun-checks) — scan resolved npm versions during installation.
- [Multi-language projects](./docs/guide.md#check-a-multi-language-project) — check lockfiles and Nix input pins at toolchain entry.
- [Contract](./docs/contract.md) — configuration, flags, and exit codes.
- [Architecture](./docs/architecture.md) — how the runner and its companion fit together.

## Native installation without Nix

The `Portable verification` workflow builds archives and checksums as CI
artifacts. Publication as a GitHub Release is a separate operation. Download the
artifact for your platform, check its SHA-256, and extract the `.tar.gz` before
installing. The archive contains both Rust binaries, fixed rules, dependency
hashes, and the installer. A bare `cargo install` or copied executable is
not a complete installation.

| Native CI target | Runtime and scanner installation |
| --- | --- |
| Linux x64 | Ubuntu 22.04 / glibc 2.35 baseline; Python 3.10+ with `venv` |
| Linux ARM64 | Ubuntu 22.04 / glibc 2.35 baseline; Python 3.10+ with `venv` |

The workflow runs native contracts and a real scanner replay on each native
target; a cross-compile alone is not evidence of runtime support. Other Linux
distributions need compatible glibc and Python; Alpine/musl and other CPU
architectures are not native archive targets. Nix can supply an isolated runtime
on its supported Linux hosts. WSL2 follows the Linux path.

From an extracted archive, choose a **new absolute installation directory**:

```sh
bash install.sh --prefix "$HOME/.local/share/checkflow/0.1.0" --python python3
export PATH="$HOME/.local/share/checkflow/0.1.0/bin:$PATH"
```

These PATH changes affect the current terminal. Persist the same `bin` directory
in your user PATH if desired. Installation needs package-index access and
downloads only prebuilt, hash-locked dependency wheels into `lib/semgrep`, using
your existing Python. Missing compatible wheels stop installation instead of
building dependencies from source; scanner installation needs no Rust or C
compiler. Runner and renderer remain native Rust and do not execute Python
source. No global Python packages, hooks, Nix, or administrator privileges are
required. On Debian/Ubuntu, Python's `venv` support may be a separate package.

Installers refuse existing prefixes. Use a new prefix when upgrading and point
PATH at its `bin`; removing an old prefix uninstalls that copy. A failed install
leaves its partial directory for inspection. The installed scanner environment
depends on its original prefix and Python installation: reinstall into a new
prefix to move it. Package-relative runner assets themselves are relocatable.
Do not remove `share/project-check/tools.json` or copy only the binaries; installed
metadata fixes the scanner and rules paths without runtime environment overrides.

Confirm the installation from a project directory:

```sh
checkflow --help
checkflow baseline --json
checkflow fast --plan --json
```

The `baseline` profile needs no manifest. `fast` and `full` need the project's
`.checkflow/config.json` and declared tools. For example, this check runs
`cargo fmt`:

```json
{
  "version": 2,
  "checks": [{
    "name": "rust-format",
    "argv": ["cargo", "fmt", "--all", "--", "--check"],
    "requires": ["cargo"],
    "timeout_seconds": 60,
    "profiles": ["fast", "full"]
  }]
}
```

Manifest versions 1/2 retain their existing semantics. Nix commands and
Nix documentation sources still require Nix; JSON/TOML/Python-literal sources do
not. The repository's own authoritative gate intentionally remains Nix-based.

For development without Nix, use Rust 1.98+ and Git:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --features test-support -- -D warnings
cargo test --locked --features test-support
cargo build --release --locked --bin checkflow --bin project-docs
```

With Nix, `just rust` and `just fast` build and test through Bazel, which reuses
unchanged crates and test results. See the [guide](./docs/guide.md#work-on-this-repository).

The feature builds a native child-process fixture for the common contracts; it
is excluded from installed packages. Unix-specific signal and shell contracts
remain additional tests. Run `bash scripts/package TARGET /new/output/directory`
to assemble an archive payload from the checkout. Rust does not need Nix;
running project checks also needs the scanner installation above. Update portable
scanner pins deliberately, then replay the immutable rules on all targets:

```sh
uv pip compile --universal --python-version 3.10 --generate-hashes --no-header \
  packaging/semgrep.in --output-file packaging/semgrep-requirements.txt
```

Nix retains its separately pinned scanner. The Nix flake exports the complete
runner, core, renderer, dev shells and native test checks for Linux x64 and
ARM64. No other operating system is supported.
