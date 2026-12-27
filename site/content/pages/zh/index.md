---
title: 命令行只声明一次，补全、帮助与检查都从它来
desc: cmdspec 是一份规范：用 YAML 描述一个命令行工具的命令、选项、参数、帮助文字与补全。一份文档，人和机器都读它。
---

一个命令行工具通常把同一件事说三遍：写在代码里、写在补全里、写在帮助里。
cmdspec 是你把这件事说一次的地方。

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

上面这一小段就是一棵完整的命令树：有哪些命令、每个命令有哪些别名、哪些选项
属于哪一级，以及每样东西在两种语言里叫什么。

## 一份文档，三个读者

<div class="cards">
  <div class="card">
    <h3>补全</h3>
    <p>命令树就是候选列表，不用再和程序本身对账。</p>
  </div>
  <div class="card">
    <h3>帮助</h3>
    <p>帮助从同一棵树渲染出来，命令存在，文档就在。</p>
  </div>
  <div class="card">
    <h3>检查</h3>
    <p>linter 找出声明与程序已经走偏的地方。</p>
  </div>
</div>

## 一条命令检查一份声明

```console
$ cmdspec lint path/to/index.yml
path/to/index.yml:12:3: error CM009 --x is not a valid option name
```

每条结果都带着行号与列号，以及一个含义永远不变的编号。`CM009` 永远是选项名
的问题，`CM011` 永远是参数编号的问题。

linter 是一个 crate，除了 YAML 解析器之外没有别的依赖：

```console
$ cargo install --path crates/cmdspec
$ cmdspec lint --severity warn --format json path/to/index.yml
```

## 它本来就说 advise 的话

cmdspec 是 **advise** 标准的实现。x-cmd 模块的 `adv/index.yml` 就是一份
cmdspec 文档，所以按 advise 剖面写的模块可以用同一个 linter 检查：

```console
$ cmdspec lint path/to/adv/index.yml --profile advise
```

## 接下来

- [规范正文](/schema/v1)（英文） —— 每个字段、每条规则
- [跑 linter](/zh/using-the-linter) —— 选项、退出码、CI 用法
- [示例](/zh/examples) —— 两种剖面各一份
- [Skill](/skills/cmdspec/) —— 给要写这种文档的 agent
