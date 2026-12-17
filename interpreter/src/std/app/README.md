# app

The module `std.app`, inside the language's own module (see [`std`](../README.md)). The host of a program
(choices 3639 to 3645, 3654 to 3659): what the framework knows of a program before the program is built, its
name, its environment, its clock and its command line, given to the function that builds it, and the error of its
start. It is a module of its own and not a part of `std.http`, as .NET keeps its host apart from ASP.NET Core: a
program with no HTTP runs the same host, `AppHost.runAsync`, with its work in the background and its end
(choices 3705 to 3710).

Types: `AppHost`, `AppError`, `SettingsError`, `Secret`, `IBackgroundService`, `AppLifetime`. Every member, with a
program that runs:
[HTTP](https://sg-lang.org/library/http#apphost) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## What is here

- `app.sg`: `AppHost` and `AppError`. `HttpApp.runAsync` in `std.http` makes the host, with `AppHost.namedAsync`,
  which checks the name and finds the environment; the clock it holds is `Clock` of `std.time`. With it the work
  in the background: `IBackgroundService`, `host.addBackground(name, work)`, `AppLifetime` (`stop()`,
  `startedAsync`) and `AppHost.runAsync`, the program with no server. The steps of a run are methods of the host
  that are not public, which a module of `std` that runs a program on the host calls in this order:
  `checkWorks`, `startWorks(group)`, `serve`, `stoppedAsync(signals)`, `endWorksAsync(ms)`, `outcome`.
  `HttpApp.runAsync` calls the same steps around its server: it binds the listeners before `startWorks`, gives
  the server the token of `stopping()`, and waits for the server between `stoppedAsync` and `endWorksAsync`,
  which it gives what the server left of the time. `checkTime` and `millisecondsOf` are the check and the
  count of a time of the section `server`, for the host's own setting and the server's. Each work
  is a task of a `TaskGroup` the runner holds, under a guard whose `dispose` counts it ended, so a panic that
  unwinds the task is seen: it is written in the log and stops the program, as an error given back does. The
  wait of `startedAsync` for the start or its token is two tasks that each hold one token, the first to end
  letting the other go. `HostSettings` is what a program with no server reads of the section `server`:
  `shutdownTimeout`.
- `settings.sg`: the reader of settings behind `host.settingsAsync<T>()` (choices 3679 to 3696) and
  `SettingsError`: the values of the two files, the environment and the command line, each with where it came
  from, and the decoder the type is read from, which lays the sources over one another. The sources are read
  once, where the host is made, and the host keeps them (choice 3698): the settings of the program are read
  from all of them but the section `server`, and that section by the framework that runs the program, into a
  type of its own (`ServerSettings` of `std.http`). A check that fails is kept as a line and its struct given
  all the same, so every level is checked at one start (choice 3703), and a text read as a `Duration` that is
  none is told as a time written with no unit (choice 3704).
- `secret.sg`: `Secret`, a text written as `***` wherever it is written and wiped where it ends (choice 3685), a
  file of its own so that a program that names none reads none of it.
- `interpreter/tests/std/app/`: the host as `start` is given it, and `AppError`; the application that runs on the
  host is tested in `interpreter/tests/std/http/ok_http_app.sg`, and the variable of the environment, set, by
  `an_app_reads_its_environment_from_its_variable` in `interpreter/tests/cli.rs`. The settings need files, variables
  and words a program cannot give itself: `an_app_reads_its_settings` there runs `interpreter/tests/app/settings.sg`
  in a folder for each case, and `an_app_reads_the_settings_of_its_server` runs `interpreter/tests/app/server.sg` the
  same way, and `an_app_with_no_server_runs_its_work` runs `interpreter/tests/app/worker.sg`: a work that stops
  the program, a signal, a work that ends, fails, panics or does not hear its token, the time of the settings,
  and two signals of the system. `cargo test` in `interpreter/`
  runs each program interpreted and compiled, under the sanitizers.

The decisions are in [the decisions of 16 December 2026](../../../../design/decisions/2026-12-16.md#the-application-of-the-framework-built),
[the settings of a program](../../../../design/decisions/2026-12-17.md#the-settings-of-a-program),
[the start and the end of a program](../../../../design/decisions/2026-12-17.md#the-start-and-the-end-of-a-program)
and the page of [the framework](../../../../design/directions/foundation/http-framework.md).
