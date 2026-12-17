# app

The module `std.app`, inside the language's own module (see [`std`](../README.md)). The host of a program
(choices 3639 to 3645, 3654 to 3659): what the framework knows of a program before the program is built, its
name, its environment, its clock and its command line, given to the function that builds it, and the error of its
start. It is a module of its own and not a part of `std.http`, as .NET keeps its host apart from ASP.NET Core: a
program with no HTTP will run the same host.

Types: `AppHost`, `AppError`, `Secret`. Every member, with a program that runs:
[HTTP](https://sg-lang.org/library/http#apphost) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## What is here

- `app.sg`: `AppHost` and `AppError`. `HttpApp.runAsync` in `std.http` makes the host; the clock it holds is
  `Clock` of `std.time`.
- `secret.sg`: `Secret`, a text written as `***` wherever it is written and wiped where it ends (choice 3685), a
  file of its own so that a program that names none reads none of it.
- `interpreter/tests/std/app/`: the host as `start` is given it, and `AppError`; the application that runs on the
  host is tested in `interpreter/tests/std/http/ok_http_app.sg`, and the variable of the environment, set, by
  `an_app_reads_its_environment_from_its_variable` in `interpreter/tests/cli.rs`. `cargo test` in `interpreter/`
  runs each program interpreted and compiled, under the sanitizers.

The decisions are in [the decisions of 16 December 2026](../../../../design/decisions/2026-12-16.md#the-application-of-the-framework-built),
[the settings of a program](../../../../design/decisions/2026-12-17.md#the-settings-of-a-program)
and the page of [the framework](../../../../design/directions/foundation/http-framework.md).
