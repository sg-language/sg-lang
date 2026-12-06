# commandline

The module `std.commandline`, inside the language's own module (see [`std`](../README.md)). The command line of a program, declared and then read the GNU way: flags, options with a value, and the words in their places, with `--help` written for it.

Types: `CommandLine`, `CommandLineArguments` (`Arguments` until choice 2966), `CommandLineError`. Every function, with programs that run: [The command line](https://sg-lang.org/library/commandline) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## What is here

- `commandline.sg`: the module.
- `interpreter/tests/std/commandline/`: programs of one file, each with the `.out` file of what it prints. `cargo test`
  in `interpreter/` runs each interpreted and compiled, under the
  sanitizers; `sg <name>.sg` there runs one, and `UPDATE_GOLDEN=1 cargo test --release --test golden` writes the
  `.out` files again.

## How it was decided and built

Each row is a decision with its reason, in the order it was made, moved here from `design/rules/library.md` when the
module left `std` as a package (choice 2287; it is a module inside `std` since choice 2964, and the rows
keep the names of their day); the choices are in [the records by day](../../../../design/decisions/README.md).

| Topic | Decision | Reason |
|---|---|---|
| <a id="the-command-line-as-built"></a>The command line, as built | `var cl = CommandLine("gifcrop", "Crops GIF images.")`, `cl.flag(name, letter, help)`, `cl.option(name, letter, valueName, help)` (the letter a `char?`, `null` for none), `cl.positional(name, help)` (must be given, in order), `cl.rest(name, help)` (the words left, once and last) and `cl.version(text)` (`--version`, no short letter); `cl.parseOrExit(read args)` gives an `Arguments` or ends the program (the help or the version to the output with 0, an error and `Try 'gifcrop --help'.` to the standard error with 2), `cl.parse(read args)` a `Result<Arguments, CommandLineError>`. GNU's way of writing: `--name value`, `--name=value`, `-vq`, `-ovalue`, options after the words, `--`, a lone `-` a word; an option takes the next word whatever it is; a long name is never shortened, and an unknown one is told the declared name at most two edits from it. `a.option(name)` gives the last value, `a.options(name)` all. What is declared or asked wrongly (a name twice, `-h`, a name not declared or declared as another kind) is a panic with what to write. The values are text. In `std/command_line.sg`. Approved on 19 November 2026, the hundred-and-twenty-seventh slice (choices 1410, 1423-1433) Since the hundred-and-forty-second slice (20 November, choice 1594, from the second scan of the library): a word in an error has the characters a reader does not see escaped, and the nearest name is looked for only among names of about its length (a word of a megabyte took a minute in the interpreter). Since the two-hundred-and-second slice (28 November 2026, choice 2287): in the official package `commandline`, `commandline.sg`. | Rust's `clap` with its builder, which also never shortens a long name; Go's `flag`, which stops at the first word and has no words that must be given; GNU's `getopt_long`, which takes `--verb` for `--verbose` |

## Licence

MIT or Apache 2.0, as the repository.
