# The rule codes

`cmdspec lint` reports one code per finding. A code never changes meaning: a
new rule gets a new code, a removed rule is retired.

Errors fail the run. Warnings and infos do not.

| Code | Severity | Rule |
|---|---|---|
| CM000 | error | The document cannot be parsed, or is not a mapping at the top level. |
| CM001 | error | A command name does not match `[a-z0-9][a-z0-9._-]*`. |
| CM002 | error | `<name>` is missing. |
| CM004 | error | `cmdspec:` declares a version other than 1. |
| CM005 | error | `<meta>` contains an unknown key, or a value of the wrong shape. |
| CM006 | error | A text field is neither a string nor a map of language keys. |
| CM007 | error | The same command name or alias is used twice at one level. |
| CM008 | error | `<meta>.default-subcmd` does not name a command in this file. |
| CM009 | error | An option name is not `--long`, `-s`, or `--long\|-s`. |
| CM010 | error | The same option is defined twice at one level. |
| CM011 | error | Argument numbers do not start at 1 or are not contiguous. |
| CM012 | error | A `<desc>` is present but empty. |
| CM013 | error | A localized field has no `en`. |
| CM014 | error | A `<tldr>` entry has no `cmd` or no `en`. |
| CM015 | error | `<subcmd:Category>` lists a name that is not a command at this level, or is not a list. |
| CM016 | error | The same category name is used twice. |
| CM017 | error | A `<ref>` URI cannot be parsed. |
| CM018 | error | A command definition contains a key that is neither `<desc>`, `sub:`, an option, nor an argument. |
| CM019 | error | A `<tldr>` entry is not a mapping. |
| CM020 | error | The file declares no command. |
| CM023 | warn | A command, an option or an argument has no `<desc>`. |
| CM024 | warn | A localized field has no `cn`. |
| CM025 | warn | A `<tldr>` entry has no `cn`. |
| CM026 | warn | A `<ref>` uses a scheme other than `cmdspec://`. |
| CM027 | warn | A localized field carries a language key other than `en` or `cn`. |
| CM028 | warn | The file uses YAML anchors, aliases or tags. |
| CM029 | warn | `<meta>.subcmd-help` has a value other than `enable` or `disable`. |
| CM030 | info | A `<tldr>` example's text contains a colon; quote the value. |
| CM031 | info | A `<subcmd:Category>` lists every command. |
| CM032 | info | A command has no options, no arguments and no nested commands. |

## The advise profile

These apply on top of the above to a file written as x-cmd writes it.

| Code | Severity | Rule |
|---|---|---|
| AP001 | error | A command is defined inside `sub:` — the profile is flat. |
| AP002 | error | A `<ref>` uses a scheme other than `x-cmd-advise://` or `x-advise://`. |
| AP003 | error | A command whose name ends in `_` is not listed in `<subcmd:dev>`. |
| AP004 | error | A command appears in more than one `<subcmd:Category>`. |

## Rules a diff can check

A declaration in the advise profile is also a record of a public interface.
These need two versions of the file, so the linter does not report them:

| Code | Severity | Rule |
|---|---|---|
| AP101 | error | An existing command was renamed or removed. |
| AP102 | error | An existing command changed position. |
| AP103 | warn | An existing command's description changed. |

Adding commands at the end is always allowed.
