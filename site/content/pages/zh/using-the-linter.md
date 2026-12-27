---
title: 跑 linter
desc: cmdspec lint 的选项、退出码、JSON 输出，以及怎么把它放进 CI。
---

```console
$ cmdspec lint <path>... [options]
```

## 选项

| 选项 | 作用 |
|---|---|
| `--severity <level>` | 报告的最低级别：`error`、`warn`、`info`。默认 `error`。 |
| `--format <format>` | `text` 或 `json`。默认 `text`。 |
| `--profile <profile>` | `cmdspec` 或 `advise`。默认 `cmdspec`；位于 `adv/` 目录下的文件自动按 `advise` 读。 |
| `--stats` | 不列具体结果，只报每条规则命中多少次。 |

## 输出长什么样

文本格式是常见的那种 —— 文件、行、列、级别、编号、一句话：

```console
$ cmdspec lint path/to/index.yml
path/to/index.yml:12:3: error CM009 --x is not a valid option name
path/to/index.yml:19:5: warn CM024 the text has no cn
```

JSON 格式是每条结果一个对象，按出现的顺序排：

```console
$ cmdspec lint path/to/index.yml --format json
[{"file":"path/to/index.yml","code":"CM009","severity":"error","line":12,"col":3,"message":"--x is not a valid option name"}]
```

每个编号对应的规则写在[规范正文](/schema/v1#12-conformance-rules)里。

## 退出码

报告出 `error` 级别的结果时，运行失败；警告与提示不会让运行失败。

契约就这一条：`cmdspec lint` 放在流水线里，声明不合规就让流水线挂，声明合规
就安静通过。

## 放进 CI

```yaml
- name: Check the command declarations
  run: |
    cargo install --path crates/cmdspec
    cmdspec lint --severity warn --format json path/to/adv/index.yml
```

两个习惯值得养成：

- **在构建工具的那个作业里顺手 lint 声明。** 声明与程序走偏，是程序的 bug。
- **先让警告在一个不挡构建的作业里报。** linter 之前写的声明通常有几条警告，
  一条一条改成错误，信号才读得清。

## 编号背后的规则

每个编号与它的规则见[规范正文](/schema/v1#12-conformance-rules)，也见
[skill 的规则表](/skills/cmdspec/references/lint-rules/)。
