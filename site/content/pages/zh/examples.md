---
title: 示例
desc: 两份 cmdspec 文档：一份用 cmdspec 剖面，一份用 advise 剖面 —— 后者是 x-cmd 的写法。
---

两份文档，两种剖面。它们都在仓库里，也都被 crate 的测试检查着。

## cmdspec 剖面的一份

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

完整文件：[examples/git.yml](https://github.com/cmdspec/cmdspec/blob/main/examples/git.yml)，
站上的原文副本：[examples/git.yml](/examples/git.yml)。

## advise 剖面的一份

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

注意差别：没有 `cmdspec:` 键，没有 `sub:`，命令与 `<name>` 并列在根级别，内部
命令 `path_` 放在 `<subcmd:dev>` 里。

完整文件：[examples/mymod.yml](https://github.com/cmdspec/cmdspec/blob/main/examples/mymod.yml)，
站上的原文副本：[examples/mymod.yml](/examples/mymod.yml)。
