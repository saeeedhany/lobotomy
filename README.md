# lobotomy

Lose your old brain, one symbol at a time.

A game for the terminal that teaches the strange side of text and code. It never explains first. It asks, you guess, and your wrong answers get a better question back. A thing gets its name and its real definition only after you have used it.

## The six worlds

1. **Regex**: describe text without listing it. From plain letters to lookbehind and catastrophic backtracking.
2. **Machines**: what a regex really is, and what it can never do.
3. **Rewriting**: compute with nothing but find and replace.
4. **Brainfuck**: a tape, a finger, eight symbols.
5. **Befunge**: code that walks on a map, and can rewrite it.
6. **Combinators**: three letters and brackets. No variables, no numbers, no memory.

Each world begins with a question that the one before it could not answer.

## How it plays

You have ten brain cells per lesson. A wrong answer costs one. The first hint of each step is free, and the next ones cost one each. At zero you black out and start the lesson over. Typing mistakes are free.

Every lesson opens with a demonstration you can step through. `ctrl t` runs your own pattern or program step by step, for free. `F1` lists every symbol you have met so far.

Regex matches light up while you type. Every other language runs in a step by step view, so you can see where your program surprised you.

As you finish lessons, the brain on the title screen turns from flesh into symbols.

**Shock therapy** asks you six random things from lessons you have finished. The **codex** keeps the definitions you have earned. The **free lab** lets you run all six languages with no questions.

**Intensive care** holds 29 hard cases, from five letter palindromes to a prime number finder, a square of stars in Brainfuck, and counting built from S and K. There are two hints and no answers. Mistakes cost nothing, but your solution is measured against the size of the doctor's. Match it for a star, or beat it.

## Themes

There are ten: Flesh, Phosphor, Candle, Paper, Gruvbox, Nord, Tokyo Night, Catppuccin, Rose Pine, and Terminal, which uses the colours of your own terminal. Pick one in the menu, or press `F2` anywhere to wear the next one.

## Install

```
cargo install --path .
lobotomy
```

It needs a terminal with true colour and at least 76 by 22 characters. Progress is kept in `~/.local/share/lobotomy/progress.json`.

## Add a lesson

Lessons are plain TOML in `content/`. Every exercise carries its own solution, and `cargo test` checks that the solution works, that each known mistake is really a mistake, and that the whole game can be played to the end. The hard cases live in `content/ward.toml` and are checked the same way.
