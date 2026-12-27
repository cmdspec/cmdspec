---
title: Declare your command line once, get completion, help and a linter
desc: "cmdspec is a specification for describing a command line tool in YAML: its commands, options, arguments, help text and completion. One document, read by people and by machines."
---

A command line tool usually says the same thing three times: in its own code,
in the shell completion, and in the help text. cmdspec is where you say it
once.

```yaml
cmdspec: 1

<name>:
  en: git
  cn: git

<desc>:
  en: Distributed version control.
  cn: 分布式版本控制。

status|st:
  <desc>:
    en: Show the state of the working tree.
    cn: 显示工作区状态。
  --short|-s:
    <desc>:
      en: Give the output in the short format.
      cn: 用简短格式输出。
```

That is a whole command tree: the commands, their aliases, the options that
belong to each of them, and what each is called in each language.

## One document, three readers

<div class="cards">
  <div class="card">
    <h3>Completion</h3>
    <p>The command tree is the candidate list. Nothing to keep in sync with the program.</p>
  </div>
  <div class="card">
    <h3>Help</h3>
    <p>Help is rendered from the same tree, so a command that exists is a command that is documented.</p>
  </div>
  <div class="card">
    <h3>Lint</h3>
    <p>The linter finds the places where the declaration and the program have drifted apart.</p>
  </div>
</div>

## Check a declaration in one command

```console
$ cmdspec lint path/to/index.yml
path/to/index.yml:12:3: error CM009 --x is not a valid option name
```

Every finding carries the line and the column, and a code that means one
thing forever. `CM009` is always an option name; `CM011` is always the
numbering of the arguments.

The linter ships as a crate with no dependency beyond a YAML parser:

```console
$ cargo install --path crates/cmdspec
$ cmdspec lint --severity warn --format json path/to/index.yml
```

## It already speaks x-cmd

cmdspec is the implementation of the **advise** standard. An x-cmd module's
`adv/index.yml` is a cmdspec document, so a module that follows the advise
profile can be checked with the same linter:

```console
$ cmdspec lint path/to/adv/index.yml --profile advise
```

## Where to go next

- [The specification](/schema/v1) — every field, every rule
- [Running the linter](/using-the-linter) — the options, the exit codes, CI
- [Examples](/examples) — two documents, one per profile
- [The skill](/skills/cmdspec/) — for an agent that has to write one of these
