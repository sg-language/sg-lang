# files

The module `std.files`, inside the language's own module (see [`std`](../README.md)). Folders and what the
system knows of a file, written in SG over the compiler's own calls (`System.list`, `System.status` and the
others): a listing of a folder, a walk through all it holds, the kind, size, times and rights of a file, a folder that paths from outside do
not lead out of, a folder watched for changes, a file mapped into memory; and paths as text, joined and taken
apart without asking the system. `File` itself, its reading and writing, is built into the compiler; what
`File.info`, `File.exists`, `File.openTemp` and `File.mapRead` give is made here.

Types: `Directory`, `DirectoryEntry`, `DirectoryRoot`, `DirectoryWalk`, `DirectoryWatcher`, `FileChange`, `FileInfo`,
`FileKind`, `MappedFile`, `SeekFrom`, `Path`. Every function, with programs that run:
[Files and folders](https://sg-lang.org/library/files) on the site.

## Naming its types

The types are seen from every file of a program, with no `require` line and no `use` line
(see [`std`](../README.md#naming-a-type)).

## What is here

- `files.sg`: folders, `FileInfo`, `FileKind`, `DirectoryRoot`, `DirectoryWalk`, `DirectoryWatcher`, `MappedFile` and
  `SeekFrom`. It is read for a program that names one of them, or calls a function of `File` that gives one.
- `path.sg`: `Path`, read for a program that names it. It keeps the length of a path's root to `std` (the
  other modules of `std` see it: `std.os` looks for a program on the `PATH` with it).
- The tests are in `interpreter/tests/cases`, where they were while these were files at the top of `std`
  (until choice 2975): `ok_files`, `ok_directory`, `ok_directory_walk`, `ok_file_map`, `ok_file_seek`, `ok_path`, `ok_path_roots`,
  `ok_watch`, `ok_watch_deep` and the others whose name starts with `ok_file`, `ok_path`, `ok_watch` or
  `error_file`. `cargo test` in `interpreter/` runs each interpreted and compiled, under the sanitizers.

The decisions are in [`design/rules/input-output.md`](../../../../design/rules/input-output.md).

## Licence

MIT or Apache 2.0, as the repository.
