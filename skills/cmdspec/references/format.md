# The format, field by field

The specification is canonical: <https://cmdspec.org/schema/v1>. This file is
the working summary of it.

## Top level

| Key | Shape | Meaning |
|---|---|---|
| `cmdspec` | integer | The version of the specification. Absent means 1. |
| `<name>` | text | The name of the tool, as it is invoked. Required. |
| `<meta>` | mapping | Behaviour flags. |
| `<synopsis>` | text | One line of usage. |
| `<desc>` | text | What the tool is for. |
| `<tip>` | text | A hint shown with the help. |
| `<tldr>` | list | The examples worth showing first. |
| `<subcmd:Name>` | list of names | A display category. |
| `<ref>` | URI or list of URIs | Another declaration to pull commands from. |
| *anything else* | mapping | A command. |

The fixed keys come first, in that order. The commands follow.

## Text

A text field is a string, or a map of language key to string:

```yaml
<desc>:
  en: Distributed version control.
  cn: 分布式版本控制。
```

The languages are `en` and `cn`; `zh` is read as `cn`. `en` is required in a
localized field; `cn` is expected but optional. A plain string means the same
in every language.

## `<meta>`

| Key | Shape | Meaning |
|---|---|---|
| `version` | integer | The version of the tool this declaration describes. |
| `default-subcmd` | command name | The command run when none is given. |
| `trailing-option` | boolean | Whether options may follow the arguments. Default false. |
| `subcmd-help` | `enable` / `disable` | Whether subcommands take `--help`. `disable` marks an efficiency tool: its subcommands take no options, and its examples all live at the root. |

## `<tldr>`

```yaml
<tldr>:
  - cmd: "git commit -m <message>"
    en: Record what is staged, with a message.
    cn: 提交暂存的内容，并附上说明。
```

`cmd` and `en` are required. `cn` is expected. Quote a text that contains a
colon.

## `<subcmd:Category>`

```yaml
<subcmd:View>:
  - status
  - log
```

A category only groups commands for the help output; it never defines one.
Every name it lists must be a command at the same level. A category name is
used once.

## Commands

```yaml
status|st:
  <desc>:
    en: Show the state of the working tree.
  sub:
    watch:
      <desc>:
        en: Watch the state change.
  --short|-s:
    <desc>:
      en: Give the output in the short format.
  <1>:
    <desc>:
      en: How much to show.
    <exec>: "___cmdspec_advise__file"
```

- The canonical name comes first; the rest are aliases. All of them are unique
  at one level.
- A command name matches `[a-z0-9][a-z0-9._-]*`.
- A nested command inherits nothing: its options and arguments are its own.
- Options belong to the level they are written in. The same option name at two
  levels is two different options.
- Arguments are `<1>`, `<2>`, ... from 1, without gaps.

## Completion

```yaml
<1>:
  <desc>:
    en: The path.
  <exec>: "___cmdspec_advise__file"
```

`<exec>` is a command whose standard output is the candidate list. Both are
shell fragments, and the tool that runs them owns their safety.

## References

```yaml
<ref>: "cmdspec://git/remote"
```

The URI is `cmdspec://<module>/<path>`. Referenced commands are appended after
the local ones and may not collide with them.
