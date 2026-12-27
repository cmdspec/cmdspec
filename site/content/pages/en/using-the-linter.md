---
title: Running the linter
desc: The options of cmdspec lint, the exit codes, the JSON output, and how to put the linter in CI.
---

```console
$ cmdspec lint <path>... [options]
```

## Options

| Option | What it does |
|---|---|
| `--severity <level>` | The lowest severity to report: `error`, `warn`, `info`. The default is `error`. |
| `--format <format>` | `text` or `json`. The default is `text`. |
| `--profile <profile>` | `cmdspec` or `advise`. The default is `cmdspec`; a file under an `adv/` directory is read as `advise` on its own. |
| `--stats` | Report the hit count of each rule instead of the findings. |

## What it prints

The text format is the usual one — a file, a line, a column, a severity, a code
and a sentence:

```console
$ cmdspec lint path/to/index.yml
path/to/index.yml:12:3: error CM009 --x is not a valid option name
path/to/index.yml:19:5: warn CM024 the text has no cn
```

The JSON format is one object per finding, in the order they appear:

```console
$ cmdspec lint path/to/index.yml --format json
[{"file":"path/to/index.yml","code":"CM009","severity":"error","line":12,"col":3,"message":"--x is not a valid option name"}]
```

The rule codes are listed in [the specification](/schema/v1#12-conformance-rules).

## Exit codes

The run fails when a finding at the `error` level is reported. Warnings and
infos never fail a run.

That is the whole contract: `cmdspec lint` in a pipeline fails the pipeline
when a declaration does not conform, and stays quiet when it does.

## In CI

```yaml
- name: Check the command declarations
  run: |
    cargo install --path crates/cmdspec
    cmdspec lint --severity warn --format json path/to/adv/index.yml
```

Two habits pay off:

- **lint the declarations in the same job that builds the tool.** A
  declaration that has drifted from the program is a bug in the program.
- **report warnings in a job that does not block the build** at first. A
  declaration written before the linter existed usually has a few warnings;
  turning them into errors one at a time keeps the signal readable.

## The rules behind the codes

Every code is listed with its rule in
[the specification](/schema/v1#12-conformance-rules), and in
[the skill](/skills/cmdspec/references/lint-rules/).
