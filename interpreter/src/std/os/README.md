# os

The module `std.os`, inside the language's own module (see [`std`](../README.md)). What a program asks of the
system beyond its files, written in SG over the compiler's own calls: running other programs, alone or joined
by pipes, with no shell reading the words; the variables of the environment it was started with; signals,
listened for and waited on; and the terminal it was started at, raw or in turns with the jobs of a shell.

Types: `Command`, `Process`, `Pipeline`, `ExitStatus`, `ProcessError`, `ProcessChange`, `Environment`,
`VariableError`, `Signal`, `Signals`, `SignalListener`, `Terminal`, `TerminalSize`, `RawMode`. Every function,
with programs that run: [Programs and the system](https://sg-lang.org/library/process) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## What is here

Each file is read for a program that names one of its types.

- `process.sg`: `Command`, `Process`, `Pipeline`, `ExitStatus`, `ProcessError`, `ProcessChange`.
- `environment.sg`: `Environment`, `VariableError`.
- `signals.sg`: `Signal`, `Signals`, `SignalListener`.
- `terminal.sg`: `Terminal`, `TerminalSize`, `RawMode`.
- The tests are in `interpreter/tests/cases`, where they were while these were files at the top of `std`
  (until choice 2976): those whose name starts with `ok_process`, `ok_signals`, `error_process`,
  `error_signals`, `panic_process` or `panic_pipeline`, and `ok_environment`. `cargo test` in `interpreter/`
  runs each interpreted and compiled, under the sanitizers.

The decisions are in [`design/rules/input-output.md`](../../../../design/rules/input-output.md).

## Licence

MIT or Apache 2.0, as the repository.
