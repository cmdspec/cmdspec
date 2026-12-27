---
name: cmdspec
description: "cmdspec — declare a CLI in YAML: command tree, options, arguments, help text, completion hooks, and the linter that checks a declaration against the spec. Load when writing or editing a cmdspec document (index.yml, cmdspec.yml), when a command line tool needs completion or help generated from one declaration, or when a declaration does not match the tool it describes."
metadata:
  related: "x-cmd/advise"
---

# cmdspec — declare a CLI in YAML

One YAML document describes one command tree: which words are commands, which
are options, which options belong to which level, what each takes, and what it
is called in each language. From that one document a tool gets completion,
help, and a linter that says where the declaration and the program disagree.

The specification is <https://cmdspec.org/schema/v1>. This skill is the short
version of it.

## When this applies

- a tool needs shell completion, or help that is not maintained twice;
- a declaration exists and the program has drifted from it;
- a command tree is written down to be read by a person and by a machine.

## The shape of a document

```yaml
cmdspec: 1

<name>:
  en: git
  cn: git

<meta>:
  version: 1
  default-subcmd: help

<desc>:
  en: Distributed version control.
  cn: 分布式版本控制。

<tldr>:
  - cmd: "git status"
    en: Show the state of the working tree.
    cn: 显示工作区状态。

status|st:
  <desc>:
    en: Show the state of the working tree.
    cn: 显示工作区状态。
  --short|-s:
    <desc>:
      en: Give the output in the short format.
      cn: 用简短格式输出。
  <1>:
    <desc>:
      en: How much to show.
      cn: 显示多少。
    <exec>: "___cmdspec_advise__file"
```

- Fixed top-level keys, in this order: `cmdspec`, `<name>`, `<meta>`,
  `<synopsis>`, `<desc>`, `<tip>`, `<tldr>`, `<subcmd:Category>`, `<ref>`.
- Every other top-level key is a **command**. Aliases are `|`-separated.
- Inside a command: `<desc>`, then `sub:` for nested commands, then options
  (`--long`, `-s`, `--long|-s`), then positional arguments (`<1>`, `<2>`).
- **Key order is significant** — it is the display order and the completion
  order. A tool that rewrites the file must preserve it.

## Checking a document

```console
$ cmdspec lint path/to/index.yml                  # errors only
$ cmdspec lint path/to/index.yml --severity warn  # errors and warnings
$ cmdspec lint path/to/index.yml --format json    # for a tool to read
$ cmdspec lint path/to/index.yml --stats          # per-rule hit counts
```

A file under an `adv/` directory is read as the advise profile on its own;
`--profile advise` says so explicitly.

## What bites most often

- **The order of the top-level keys.** The fixed keys come first, in the order
  above; the commands follow.
- **Subcommands live at the root**, not under a `<subcmd>` key. There is no
  such key; a command is a key of the root.
- **Arguments are numbered from 1, without gaps.** `<2>` without `<1>` is an
  error.
- **Every text needs `en`.** `cn` is optional but expected.
- **A `<tldr>` example needs `cmd` and `en`**; quote the text if it has a
  colon.

## Reference

- [references/format.md](references/format.md) — every field, every shape
- [references/lint-rules.md](references/lint-rules.md) — the rule codes
- [references/advise-profile.md](references/advise-profile.md) — cmdspec as
  x-cmd writes it
