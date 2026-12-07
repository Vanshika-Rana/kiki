# 🦀 Kiki

A tiny pixel crab who explains your Rust compiler errors in plain English.

I'm learning Rust, and compiler errors can feel scary. So I built Kiki: she
runs `cargo check` for you and explains each error like you're five.
Her mood shows how your code is doing:

- 💚 **green**, with sparkles: no errors
- ❤️ **red**: 1 to 3 errors
- 💙 **blue**, crying: 4 or more errors

![Kiki](https://raw.githubusercontent.com/Vanshika-Rana/kiki/main/docs/kiki.png)

## What she does

- `kiki check` – checks your project and explains every error
- `kiki explain E0382` – explains one error code
- `kiki stats` – shows the mistakes you make most often
- `kiki watch` – a live full-screen view with the broken line of code
  (j/k to move, r to re-check, q to quit)

## Install

```
cargo install kiki-crab
```

This installs the `kiki` command. Or from source:

```
git clone https://github.com/Vanshika-Rana/kiki
cd kiki
cargo install --path .
```

Then, inside any Rust project:

```
kiki check
```

## How it works

Kiki runs `cargo check --message-format=short`, parses each error line,
looks the error code up in a built-in book of plain-English explanations
(`data/errors.json`), and remembers your most common mistakes in
`~/.kiki/history.json`.

Built with [clap](https://crates.io/crates/clap),
[ratatui](https://crates.io/crates/ratatui),
[serde](https://crates.io/crates/serde) and
[thiserror](https://crates.io/crates/thiserror).

## Built while learning

This is my first real Rust project, built step by step while learning Rust.

## License

MIT