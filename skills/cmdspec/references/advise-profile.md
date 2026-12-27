# The advise profile

x-cmd writes cmdspec documents. A document in the advise profile is a
conforming cmdspec document with these differences.

## Where it lives

```
<module>/adv/index.yml
```

The linter reads any file under an `adv/` directory as the advise profile;
`--profile advise` says so explicitly.

## What changes

| cmdspec | advise |
|---|---|
| Commands may nest with `sub:`. | The tree is flat. A nested command is a separate x-cmd module. |
| References are `cmdspec://<module>/<path>`. | References are `x-cmd-advise://<module>/<path>`. |
| Any command may be in any category. | A command whose name ends in `_` is internal and must be listed in `<subcmd:dev>`. A command is in one category only. |

## The shape of it

```yaml
<name>:
  en: mymod
  cn: mymod

<meta>:
  version: 1
  default-subcmd: ls
  subcmd-help: disable

<desc>:
  en: An example module.
  cn: 一个示例模块。

<tldr>:
  - cmd: "x mymod ls"
    en: List the items.
    cn: 列出所有条目。

<subcmd:View>:
  - ls
  - cat

<subcmd:dev>:
  - path_

ls|list:
  <desc>:
    en: List all the items.
    cn: 列出所有条目。

path_:
  <desc>:
    en: Print the path of the configuration.
    cn: 打印配置文件的路径。
```

Note what is not here: the commands are at the root, next to `<name>` and
`<desc>`, not under a `<subcmd>` key. There is no `<subcmd>` key in cmdspec at
all — a command is a key of the root, and `<subcmd:Category>` only groups
commands for the help output.

## Changing a declaration

An advise declaration is a public interface. Changing it follows rules that
need two versions of the file to check:

- an existing command is not renamed or removed;
- an existing command does not change position;
- new commands are appended at the end.

Adding is always allowed; taking away is a breaking change to every script
that used the old name.
