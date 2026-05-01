# gabilgathol

Gabilgathol is a personal forge of small Rust command-line tools.

The workspace starts with `gitli`, a Git helper focused on making everyday repository state easier to inspect and act on. Later, the workspace may grow with additional tools such as `narvi` for networking workflows and `durin` for homelab assistance.

## Planned tools

- `gitli`: Git helper CLI
- `narvi`: network tool, planned for later
- `durin`: homelab assistant, planned for later

## Workspace layout

This repository is intended to become a Rust workspace with crates stored under `crates/`.

Expected initial structure:

```text
.
├── Cargo.toml
├── crates/
│   └── gitli/
│       ├── Cargo.toml
│       └── src/
│           └── main.rs
└── README.md
```

## Phase 1

The first milestone is repository and workspace setup:

1. Create the Rust workspace.
2. Add the `gitli` binary crate under `crates/gitli`.
3. Verify the workspace builds with Cargo.
4. Commit the initial structure.

## Phase 2

The first `gitli` command will be:

```text
gitli inspect
```

Initial behavior will stay intentionally simple:

- show the current Git branch
- show staged and unstaged changes
- show ahead/behind information when available
- suggest a simple next step

The first version will shell out to `git` and focus on learning Rust basics before adding more advanced dependencies.
