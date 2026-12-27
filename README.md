# cmdspec

**cmdspec** is a specification for declaring a command line tool in YAML, and
the tooling around it.

A cmdspec document describes one command tree: which words are commands, which
are options, which options belong to which level, what each one takes, and
what it is called in each language. From that declaration a tool can offer
completion, render help, and check that the declaration still matches the
program it describes.

cmdspec is the implementation of the **advise** standard. x-cmd's
`adv/index.yml` is a cmdspec document written in the *advise profile*.

- The specification: [spec/v1.md](spec/v1.md) — also served at
  <https://cmdspec.org/schema/v1>
- The site: <https://cmdspec.org>
- The linter: `crates/cmdspec` — `cargo install --path crates/cmdspec`

## What is in this repository

| Path | What it is |
|---|---|
| `spec/v1.md` | The specification. This is the source of truth; everything else follows it. |
| `crates/cmdspec` | The reference implementation: a loader, a linter and a CLI. |
| `examples/` | Documents written to the spec, one per profile. |
| `skills/cmdspec/` | The skill: how to write a cmdspec document, and how to read one. |
| `site/` | The site behind cmdspec.org. |

## The linter

```console
$ cmdspec lint path/to/index.yml
path/to/index.yml:12:3: error CM009 --x is not a valid option name

$ cmdspec lint path/to/adv/index.yml --profile advise
$ cmdspec lint path/to/adv/index.yml --severity warn --format json
$ cmdspec lint path/to/adv/index.yml --stats
```

A file under an `adv/` directory is read as the advise profile by itself;
`--profile` overrides that.

The linter is a library first: the crate never touches the filesystem or the
environment outside of the `cmdspec lint` command, so it can be compiled to
wasm32 and called from a browser or from Go.

## A document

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
```

Read the specification for the rest: <https://cmdspec.org/schema/v1>

## Licence

Apache-2.0. See [LICENSE](LICENSE).
