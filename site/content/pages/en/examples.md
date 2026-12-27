---
title: Examples
desc: "Two cmdspec documents: one in the cmdspec profile, one in the advise profile, the way x-cmd writes them."
---

Two documents, one per profile. Both are in the repository, and both are
checked by the tests of the crate.

## A document in the cmdspec profile

```yaml
cmdspec: 1

<name>:
  en: git
  cn: git

<meta>:
  version: 1
  default-subcmd: help
  trailing-option: true

<synopsis>: "git [options] <command>"

<desc>:
  en: Distributed version control.
  cn: 分布式版本控制。

<tldr>:
  - cmd: "git status"
    en: Show the state of the working tree.
    cn: 显示工作区状态。

<subcmd:View>:
  - status
  - log

status|st:
  <desc>:
    en: Show the state of the working tree.
    cn: 显示工作区状态。
  --short|-s:
    <desc>:
      en: Give the output in the short format.
      cn: 用简短格式输出。
```

The whole file: [examples/git.yml](https://github.com/cmdspec/cmdspec/blob/main/examples/git.yml),
and the raw copy on this site: [examples/git.yml](/examples/git.yml).

## A document in the advise profile

```yaml
<name>:
  en: mymod
  cn: mymod

<meta>:
  version: 1
  default-subcmd: ls
  subcmd-help: disable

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

Note the differences: no `cmdspec:` key, no `sub:`, the commands at the root
next to `<name>`, and the internal command `path_` in `<subcmd:dev>`.

The whole file: [examples/mymod.yml](https://github.com/cmdspec/cmdspec/blob/main/examples/mymod.yml),
and the raw copy on this site: [examples/mymod.yml](/examples/mymod.yml).
