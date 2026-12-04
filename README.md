# Zed extension for the Move language

This extension provides a tree-sitter and language server integration for the
[Move language](https://docs.sui.io/concepts/sui-move-concepts).

## Prerequisites

The extension runs [move-analyzer](https://github.com/MystenLabs/sui/tree/main/external-crates/move/crates/move-analyzer),
the Move language server maintained by Mysten Labs. It looks for it on your `PATH` in this order:

1. a standalone `move-analyzer` binary;
2. the `sui` CLI, which ships the same server as `sui analyzer`. If you already have `sui`
   installed, there is nothing else to install.

To install the standalone server with [suiup](https://github.com/MystenLabs/suiup):

```bash
suiup install move-analyzer@mainnet
```

You can also build it from source, which takes a while:

```bash
cargo install --locked --git https://github.com/MystenLabs/sui sui-move-lsp
```

Make sure the directory that holds the binary is on your `PATH` (`~/.local/bin` for suiup,
`~/.cargo/bin` for cargo), for example:

```bash
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc && source ~/.zshrc
```

## Features

- Syntax highlighting, outline, bracket matching and snippets, based on the
  [tree-sitter grammar](https://github.com/MystenLabs/sui/tree/main/external-crates/move/tooling/tree-sitter)
  in the Sui repository.
- Diagnostics and lints from the Move compiler.
- Go to definition, go to type definition, find references, and hover documentation.
- Rename. An alias is renamed apart from the name it stands for; modules and symbols defined in
  dependencies cannot be renamed.
- Completions after `.` and `::`, with auto-imports.
- Quick fixes that import or fully qualify unbound names.
- Inlay hints for types and parameter names.
- A run button next to each `#[test]` and `#[random_test]` function, and tasks to run
  `sui move build` and `sui move test` (run `task: spawn`).

## Configuration

move-analyzer reads its options when it starts. Add them to your Zed `settings.json` and run
`editor: restart language server` to apply them. The defaults are:

```jsonc
{
  "lsp": {
    "move-language-server": {
      "initialization_options": {
        // "default", "all" or "none"
        "lintLevel": "default",
        // Offer auto-imports in completions
        "autoImports": true,
        // Type and parameter name inlay hints
        "inlayHintsType": true,
        "inlayHintsParam": true
      }
    }
  }
}
```

Zed hides inlay hints unless you turn them on:

```jsonc
{
  "inlay_hints": { "enabled": true }
}
```

To run a particular binary, set its path. For example, to run the server from a specific `sui`:

```jsonc
{
  "lsp": {
    "move-language-server": {
      "binary": {
        "path": "/path/to/sui",
        "arguments": ["analyzer"]
      }
    }
  }
}
```

## Troubleshooting

### Tests fail with "Active environment … does not correspond to any of environments defined for the package"

`sui move build` and `sui move test` build for your active Sui client environment
(`sui client active-env`). When the package doesn't define it, for example `localnet` in a package
that defines only `testnet` and `mainnet`, they stop with this error. Switch to an environment the
package defines:

```bash
sui client switch --env testnet
```

Or keep your environment and pass one to the tests of a project. A task tagged `move-test` in the
project's `.zed/tasks.json` replaces the command of the run button (open files pick it up after
their next edit):

```json
[
  {
    "label": "sui move test -e testnet $ZED_CUSTOM_test_name",
    "command": "sui",
    "args": ["move", "test", "-e", "testnet", "$ZED_CUSTOM_test_name"],
    "cwd": "$ZED_DIRNAME",
    "tags": ["move-test"]
  }
]
```

## About Move

Move is an open source language for writing safe packages to manipulate on-chain objects
(sometimes referred to as "smart contracts").

Move is a platform-agnostic language to enable common libraries, tooling, and developer
communities across blockchains with vastly different data and execution models.

Move is adaptable to meet the needs of the blockchain the code operates on,
see Move on Sui to review enhancements made to Move for optimization on the Sui blockchain.


## Coffee fund ☕️

[0xb9d30b01ec73d8e0e64ce8dabd3d74b2e20bc98b9bf0e0b421cfb6f33fc1a45d](https://suiscan.xyz/mainnet/account/0xb9d30b01ec73d8e0e64ce8dabd3d74b2e20bc98b9bf0e0b421cfb6f33fc1a45d) 💧✨
