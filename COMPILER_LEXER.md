# How the compiler and lexer work

## Compilation flow

When you run the `compile` command, the program:

1. Reads the `.noor` file through `reader::read_file`.
2. Passes its text to the public `lexer` function.
3. Prints the resulting tokens.

For example:

```text
noor compile Test/Hello.noor
```

## What the lexer returns

The lexer scans each line for special syntax (`#`, `##`, and `<br/>`) and keeps
ordinary text as continuous segments instead of splitting it into words.

- `# Hello World` becomes a `Header` token with the value `Hello World`.
- `## Hello World` becomes a `Subheader` token with the value `Hello World`.
- Headings can also appear inline, e.g. `What about now? ## Hi!!!` becomes
  `Text("What about now?")` followed by `Subheader("Hi!!!")`. A marker must
  start a segment (beginning of line or after whitespace) and be followed by
  whitespace, so `#tag` and `C#` stay text.
- `<br/>` becomes `Newline("<br/>")` (an explicit newline) and can appear
  anywhere in a line. Margins around a segment are trimmed, while whitespace
  inside a segment is preserved.
- A `Newline("")` token is appended after each input line, unless the line
  already ended with `<br/>`.

## The compile error and its fix

The lexer implementation returns `Vec<Token>`, but the public wrapper in
`src/lexer/mod.rs` previously called it without returning its result. A Rust
function without a return expression returns `()`, the unit type. As a result,
the compiler could not use that call where `compile.rs` expected a token
vector (`expected Vec<Token>, found ()`).

The wrapper now declares that it returns `Vec<token::Token>` and returns the
implementation's result. `compile.rs` can then use the inferred vector type
directly. A regression test checks that tokens pass through the public lexer
API.

Run the tests with:

```text
cargo test
```
