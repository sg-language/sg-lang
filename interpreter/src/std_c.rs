//! The C files of `std` (`extern "./hacl/chacha20poly1305.c" { ... }`, choice 3314), as `sg` carries
//! them: each written out whole, with everything it is made of in it.
//!
//! They are the same for every program, and 9 MB of C, so they are written once, where `sg` is
//! built (choice 4590): `build.rs` has `src/hacl.rs` write them. Their licences are here too, since
//! the machine code goes in without the comments its files start with.

include!(concat!(env!("OUT_DIR"), "/std_c_files.rs"));

/// What the path of a C file of `std` starts with, where a C file of a program has the place it
/// lies at.
pub const BUILT_IN: &str = "<built-in>/std/";

/// The licence of the files of HACL\* (`dist/LICENSE.txt`, choice 3311).
pub const HACL_LICENSE: &str = include_str!("runtime/hacl/LICENSE.txt");

/// The licence of the files of fiat-crypto, the MIT licence of the three it is under (choice 3345),
/// and the list of authors it names.
pub const FIAT_LICENSE: &str = include_str!("runtime/fiat/LICENSE-MIT");
pub const FIAT_AUTHORS: &str = include_str!("runtime/fiat/AUTHORS");

/// The licence of s2n-bignum, of whose three (Apache-2.0, ISC and MIT-0) each may be taken, but for
/// the files of AES-GCM, which come from OpenSSL's and are under the first alone (choice 4420).
pub const S2N_LICENSE: &str = include_str!("runtime/s2n/LICENSE");

/// The licence of the files of BoringSSL, Apache-2.0 (choice 4423).
pub const BORING_LICENSE: &str = include_str!("runtime/boring/LICENSE");

/// The licences go with the compiler: in the program `sg` itself, though nothing in it reads them.
#[used]
static LICENSES: [&str; 5] = [HACL_LICENSE, FIAT_LICENSE, FIAT_AUTHORS, S2N_LICENSE, BORING_LICENSE];

/// The path of the C file `written` (`./hacl/chacha20poly1305.c`) names in a file of the module
/// of `std` whose folder is `folder` (`internal`), if `std` has it.
pub fn path(folder: &str, written: &str) -> Option<String> {
    let name = format!("{folder}/{}", written.strip_prefix("./")?);
    FILES.iter().any(|(file, _)| *file == name).then(|| format!("{BUILT_IN}{name}"))
}

/// The C file of `std` at `path` (one `path` gave), written out whole.
pub fn text(path: &str) -> Option<&'static str> {
    let name = path.strip_prefix(BUILT_IN)?;
    FILES.iter().find(|(file, _)| *file == name).map(|(_, text)| *text)
}
