<div align="center">

<img src="assets/banner.png" alt="lobotomy: a brain made of symbols, next to the title menu">

<h3>Learn regex, Brainfuck and other strange languages by playing.</h3>

A terminal game that starts from zero and asks better questions when you are wrong.

</div>

## Play

```sh
cargo install --git https://github.com/saeeedhany/lobotomy
lobotomy
```

You need [Rust](https://rustup.rs) and a terminal of at least 76 by 22 characters.

## How it works

**Watch** an idea run, step by step. **Try** it yourself, with live feedback while you type. **Name** it, once you have used it.

<div align="center">

<img src="assets/lesson.png" alt="A lesson: the pattern is almost right, and the doctor asks what is missing">

</div>

A wrong answer costs one of your ten brain cells. Lose them all and the lesson starts over. Finish lessons, and the brain on the title screen slowly turns into symbols.

## Six worlds, 42 lessons

1. **Regex**: describe text without listing it
2. **Machines**: find out what a regex can never do
3. **Rewriting**: compute with only find and replace
4. **Brainfuck**: a tape, a finger, eight symbols
5. **Befunge**: code that walks on a map
6. **Combinators**: everything, from three letters

## When you want more

**Intensive care**: 29 hard cases, scored by the size of your solution. Can a regex find prime numbers?

**Shock therapy**: six random questions from lessons you have finished.

**Free lab**: all six languages, no questions.

## Ten themes

<div align="center">

<img src="assets/themes.png" alt="The same brain in all ten themes">

Flesh, Phosphor, Candle, Paper, Gruvbox<br>
Nord, Tokyo Night, Catppuccin, Rose Pine, Terminal

Press <kbd>F2</kbd> to change it at any time.

</div>

## Add your own lesson

Lessons are plain TOML in [`content/`](content). Run `cargo test` to check that yours can be solved.

<div align="center">
<br>
<sub><a href="LICENSE">MIT</a>. No brains were harmed. Yours is next.</sub>
</div>
