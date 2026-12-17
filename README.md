# klassfmt

A standalone formatter for the [Klass](https://github.com/motlin/klass) DSL,
plus its embedded use in Markdown documentation.

`klassfmt` parses `.klass` source with a tree-sitter grammar, lowers it to a
Wadler-style `Doc` IR, and prints it in the canonical Klass style. It also
formats the ` ```klass ` fenced code blocks inside Markdown files, leaving all
prose and every other fence untouched.

## Usage

Install the latest tagged version from GitHub:

```sh
cargo install --locked --git https://github.com/motlin/klassfmt --tag v0.1.0
```

```sh
# Format a file to stdout
klassfmt path/to/model.klass

# Format stdin (declare the filename so Markdown vs Klass is detected)
klassfmt --stdin-filepath model.klass < model.klass

# Rewrite files in place
klassfmt --write src/**/*.klass

# Exit non-zero if any file is not already formatted (CI gate)
klassfmt --check src/**/*.klass

# List only the files that would change
klassfmt --list-different src/**/*.klass
```

### Markdown

Files ending in `.md` / `.markdown` are processed as Markdown: only their
` ```klass ` code blocks are reformatted, and everything else is preserved
byte-for-byte. A block whose contents are not valid Klass (documentation
fragments) is left exactly as written.

```sh
klassfmt --write docs/**/*.md          # auto-detected from the extension
klassfmt --markdown --check CHANGES.md # force Markdown mode for any name
```

The same modes (`--check`, `--write`, `--list-different`, `--stdin-filepath`)
apply to both `.klass` and Markdown inputs, and a single invocation may mix them.

### Options

| Flag                              | Default | Meaning                                                         |
| --------------------------------- | ------- | --------------------------------------------------------------- |
| `--use-tabs [true\|false]`        | `true`  | Indent with a tab per level (or `--use-tabs false` for spaces). |
| `--tab-width <n>`                 | `4`     | Columns per indentation level (tab display width).              |
| `--markdown`                      | off     | Force Markdown mode regardless of file extension.               |
| `--no-error-on-unmatched-pattern` | off     | Exit successfully when no file paths are provided.              |

Defaults match the Klass repo's `.prettierrc.json5`.

### Wrapping is not width-based

There is no `--print-width`. Wrapping decisions never depend on how long a line
would be: a construct that can break always breaks. A criteria chain with more
than one operand puts each operand on its own line, and a multi-path `orderBy`
puts each path on its own line, even when the flat form would easily fit.

This is deliberate. Width-driven wrapping makes formatting non-local — adding a
character to one operand can reflow the whole expression, so unrelated lines
churn in diffs. Unconditional breaking keeps every construct's shape a function
of its own structure alone.

### Modifiers are sorted

Each modifier list prints in one canonical order, so `key id` and `id key`
both format to `id key`. The sort is stable and never removes a repeated
modifier.

Property, association end and parameter modifiers share a single order. Each
list allows only some of them and prints the ones it has in this order:

`id` `key` `owned` `valid` `system` `from` `to` `version` `createdBy`
`createdOn` `lastUpdatedBy` `userId` `derived` `final` `private`

Classifier modifiers print as `systemTemporal` `validTemporal` `bitemporal`
`versioned` `audited` `transient`, and class service modifiers as `read`
`write` `create` `update` `delete`.

## Pre-commit hook

`klassfmt` can be wired into [pre-commit](https://pre-commit.com/) so that both
`.klass` files and the ` ```klass ` fences inside Markdown are formatted on
every commit. Pre-commit installs and caches the formatter from the tagged
source, so projects and CI runners do not need to install it separately.

```yaml
- repo: https://github.com/motlin/klassfmt
  rev: v0.1.0
  hooks:
      - id: klassfmt
      - id: klassfmt-markdown
```

Install the hooks with `pre-commit install`. To run them across the whole
repository once (e.g. right after adding the config):

```sh
pre-commit run klassfmt --all-files
pre-commit run klassfmt-markdown --all-files
```

## Development

```sh
cargo test                 # unit, corpus, CLI, golden, and markdown tests
cargo test --test corpus_churn churn -- --ignored --nocapture   # churn report
```

The 117 vendored `.klass` files in `tests/corpus/` are the canonical style
reference. See the notes in `src/printer.rs` for the deliberate canonicalization
choices (no colon alignment; stacked modifiers; tab indentation) made where the
hand-written corpus is internally inconsistent.
