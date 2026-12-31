//! The files of a program. A folder is a module: the files in it are one module, named by the
//! path of the folder from the root of the program (`shop/stock` is `shop.stock`). The root
//! itself is the module without a name, where `main` is.
//!
//! All the files are kept as one text, one after the other, so a position in that text says
//! which file it is in.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::ast::ModuleMap;
use crate::fetch;
use crate::project::{self, Project};

use crate::diag::Span;
use crate::lexer::{lex, Part, Tok, Token};

/// The module of the types the language writes in SG and brings along (`Duration`, `Instant`,
/// `DateTime`): seen from every module with nothing written. No folder of a program has this name.
pub const STD_MODULE: &str = "std";

/// The files of the language's own module, each with the types it brings: a program that names
/// one of them gets the file.
static STD_FILES: &[(&str, &str, &[&str])] = &[
    ("time.sg", include_str!("std/time.sg"), &["Duration", "Instant", "DateTime", "DateTimeOffset", "Date", "TimeOfDay", "DayOfWeek", "DateError", "Clock"]),
    ("random.sg", include_str!("std/random.sg"), &["Random", "SecureRandom"]),
    ("secret.sg", include_str!("std/secret.sg"), &["Secret"]),
    ("atomic.sg", include_str!("std/atomic.sg"), &["MemoryOrder"]),
    ("log.sg", include_str!("std/log.sg"), &["Log", "LogLevel", "LogFormat", "LogText", "LogLine", "Logger", "ILogOutput", "LogOutputError", "LogOutputOptions", "LogFeed", "LogBatch", "LogRecord", "LogField", "LogValue"]),
    ("streams.sg", include_str!("std/streams.sg"), &["IReader", "IWriter", "IAsyncReader", "IAsyncWriter", "ISeekableReader", "IStream", "ISplitStream", "IReadHalf", "IWriteHalf", "StreamHalves", "MemoryReader", "MemoryWriter"]),
    ("decimal.sg", include_str!("std/decimal.sg"), &["decimal", "Rounding"]),
    ("uuid.sg", include_str!("std/uuid.sg"), &["Uuid", "UuidError"]),
];

include!(concat!(env!("OUT_DIR"), "/std_names.rs"));

/// The calls only the language's own module makes are written in front with these (`System.open`,
/// `System.wall`, `Entropy.fill`).
const COMPILER_NAMES: &[&str] = &["System", "Entropy"];

/// Whether `name` is kept for the language's own module, so that no package and no folder of a
/// program is given it (choice 2636): what the compiler's own calls are written with, every
/// name a file of `std` or of a module inside it declares at the top that starts with a capital
/// (`LogFrom`, `Civil`, `UnicodeHiddenRanges`; choice 2970), and the types the modules inside
/// `std` give (`Json`, `Hex`; choice 2964).
pub fn is_std_name(name: &str) -> bool {
    COMPILER_NAMES.contains(&name) || STD_NAMES.contains(&name) || std_module_of_type(name).is_some()
}

/// Whether a module written after `use` is the language's own or is looked for inside it: `std`,
/// `std.time`. No folder of a program and no package is named `std`, so nothing else is meant.
pub fn names_std(module: &str) -> bool {
    module.strip_prefix(STD_MODULE).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

/// What a line that names the language's own module is told (choices 545, 2696, 2697): the
/// module is seen with no line.
pub fn use_of_std(span: Span, module: &str) -> crate::diag::Diag {
    // `use std.internal`: a module kept for `std` gives a program nothing (choices 1561, 3350).
    if let Some(inner) = std_module(module).filter(|inner| kept_for_std(inner)) {
        return crate::diag::Diag::error(span, format!("the module `{}` inside `std` is kept for the other modules of `std`, and a program names none of its types", inner.name)).note("a folder `internal` keeps what is inside it for the folder that holds it");
    }
    let diag = crate::diag::Diag::error(span, "`std` is the language's own module, and its types are seen from every module");
    // `use std.json`: the types of a module inside `std` are seen so too (choice 2965).
    match std_module(module) {
        Some(inner) => diag.hint(no_line_for(inner)),
        None => diag.hint("take the line away: `Duration`, `Instant` and `DateTime` need no `use`"),
    }
}

/// The hint of a `use` line that names a module inside `std`, `use std.json` or `use json`
/// (choices 2965, 2967): "take the line away: `Json`, `JsonValue` and the other types of `std`
/// need no `use`". The module itself is not named: a message writes `std.json` as `json`, which
/// is the line it refuses.
pub fn no_line_for(inner: &StdModule) -> String {
    let types: Vec<String> = inner.types.iter().take(2).map(|name| format!("`{name}`")).collect();
    format!("take the line away: {} and the other types of `std` need no `use`", types.join(", "))
}

/// What a line that names a module as another language does is told beside its mistake (choices
/// 2697, 2698, 2702, 2703).
pub const STD_NEEDS_NO_LINE: &str = "`std`, the language's own module, needs no line: its types are seen from every module";

/// How a file of the language's own module writes the names of modules: it reaches its own
/// alone, whatever the program and its packages name (choice 2604).
fn std_map() -> Arc<ModuleMap> {
    Arc::new(ModuleMap { language: true, ..ModuleMap::default() })
}

/// The files of the language's own module, a name and its text each, as they are written to the
/// disk for an editor to open (choice 2479).
pub fn std_files() -> Vec<(&'static str, &'static str)> {
    STD_FILES.iter().map(|(name, text, _)| (*name, *text)).chain(STD_MODULES.iter().flat_map(|inner| inner.files.iter().map(|(name, text, _)| (*name, *text)))).collect()
}

/// Whether `folder` holds the sources of the language's own module, as `interpreter/src/std` of
/// the repository of SG does: it is named `std` and has a file of each name of the module
/// (choice 2512). No folder of a program has this name.
pub fn is_std_source_folder(folder: &Path) -> bool {
    folder.file_name().is_some_and(|name| name == STD_MODULE) && STD_FILES.iter().all(|(name, _, _)| folder.join(name).is_file())
}

/// The folder of the sources of the language's own module that `file` is one of: the folder it
/// lies in, or for a file of a module inside `std` (`std/files/path.sg`, choice 2964) the folder
/// above that.
pub fn std_source_root(file: &Path) -> Option<PathBuf> {
    let folder = file.parent()?;
    if is_std_source_folder(folder) {
        return Some(folder.to_path_buf());
    }
    let above = folder.parent()?;
    let name = folder.file_name()?.to_str()?;
    (is_std_source_folder(above) && STD_MODULES.iter().any(|inner| inner.name == name)).then(|| above.to_path_buf())
}

/// The language's own module read from its sources in `folder` (choice 2512), as an editor shows
/// them while they are written: every `.sg` file there, in the module `std`, and the files of the
/// modules inside it, each in its module (`std.files`), by their paths, from `open` when the
/// editor holds them, so that the calls only `std` may make are allowed and its files see what
/// each other keep to themselves.
pub fn load_std_over(folder: &Path, open: &HashMap<PathBuf, String>) -> Result<Sources, String> {
    let mut sources = Sources { text: String::new(), files: Vec::new(), root: Some(folder.to_path_buf()), lib_dirs: Vec::new(), static_program: false, map: Arc::default(), packages: Vec::new(), name: STD_MODULE.to_string(), only_test: None, embedded: Default::default() };
    let read = |file: &Path| match open.get(file) {
        Some(text) => Ok(text.clone()),
        None => crate::reading::source(file, Some(folder)),
    };
    for file in sg_files(folder) {
        let text = read(&file)?;
        sources.add(file.to_string_lossy().into_owned(), STD_MODULE, &text, true, std_map());
    }
    for inner in STD_MODULES {
        let map = std_module_map(inner);
        for (name, _, _) in inner.files {
            let file = folder.join(name);
            let text = read(&file)?;
            sources.add(file.to_string_lossy().into_owned(), inner.module, &text, true, map.clone());
        }
    }
    Ok(sources)
}

/// The path a file of the language's own module has in a program, `<built-in>/std/time.sg`:
/// its name, when `path` is one.
pub fn std_file_name(path: &str) -> Option<&str> {
    path.strip_prefix("<built-in>/std/")
}

/// A module inside the language's own module (choice 2964): written in SG, with the privileges of
/// `std` (choice 2970), its files read each when a file names one of its types. Its `public` types
/// are seen from every module with nothing written, as the types of `std` are (choice 2965); what
/// it keeps to itself stays in it.
pub struct StdModule {
    /// The folder of its files in `src/std/`.
    pub name: &'static str,
    /// The module its files are, `std.json`. No file writes it: it keeps the names of one module
    /// apart from those of another and of the files of `std` itself.
    pub module: &'static str,
    /// Its files, each by its path from `src/std/`, its text and the types that bring it: a file
    /// is read when a file of the program, of `std` or of a module names one of them, as a file at
    /// the top of `std` is.
    pub files: &'static [(&'static str, &'static str, &'static [&'static str])],
    /// The types it gives every file.
    pub types: &'static [&'static str],
}

/// The modules inside `std` (choices 2964, 2972 to 2976). Those of `json` to `sql` were the official
/// packages of choices 2266 and 2287, each taken by a `require` line and a `use` line; `files`,
/// `os`, `net`, `hash` and the category of `unicode` were files of `std` itself. A file names their
/// types with no line (choice 2965).
pub static STD_MODULES: &[StdModule] = &[
    StdModule { name: "json", module: "std.json", files: &[("json/json.sg", include_str!("std/json/json.sg"), JSON), ("json/decode.sg", include_str!("std/json/decode.sg"), JSON), ("json/stream.sg", include_str!("std/json/stream.sg"), JSON), ("json/inplace.sg", include_str!("std/json/inplace.sg"), JSON)], types: JSON },
    StdModule { name: "regex", module: "std.regex", files: &[("regex/regex.sg", include_str!("std/regex/regex.sg"), REGEX)], types: REGEX },
    StdModule {
        name: "compression",
        module: "std.compression",
        files: &[
            ("compression/compression.sg", include_str!("std/compression/compression.sg"), &["Deflate", "Zlib", "Gzip", "Compressor", "Decompressor", "AsyncCompressor", "AsyncDecompressor", "Compression", "Decompression", "CompressError", "ZipReader", "ZipWriter"]),
            ("compression/zip.sg", include_str!("std/compression/zip.sg"), &["ZipReader", "ZipWriter", "ZipEntry", "ZipMethod", "ZipError"]),
        ],
        types: &["Deflate", "Zlib", "Gzip", "Compressor", "Decompressor", "AsyncCompressor", "AsyncDecompressor", "Compression", "Decompression", "CompressError", "ZipReader", "ZipWriter", "ZipEntry", "ZipMethod", "ZipError"],
    },
    StdModule {
        name: "http",
        module: "std.http",
        files: &[
            ("http/http.sg", include_str!("std/http/http.sg"), HTTP),
            ("http/headers.sg", include_str!("std/http/headers.sg"), &["HttpHeaders", "HttpHeaderError", "HttpMethod", "HttpConnection", "HttpRequest", "HttpClientConnection"]),
            ("http/url.sg", include_str!("std/http/url.sg"), &["Url", "UrlError", "HttpClientConnection"]),
            ("http/client.sg", include_str!("std/http/client.sg"), HTTP_CLIENT),
            ("http/pool.sg", include_str!("std/http/pool.sg"), HTTP_POOL),
            ("http/content.sg", include_str!("std/http/content.sg"), HTTP_POOL),
            ("http/server.sg", include_str!("std/http/server.sg"), HTTP_SERVER),
            ("http/form.sg", include_str!("std/http/form.sg"), HTTP_SERVER),
            ("http/connection.sg", include_str!("std/http/connection.sg"), HTTP_SERVER),
            ("http/context.sg", include_str!("std/http/context.sg"), HTTP_SERVER),
            ("http/frames.sg", include_str!("std/http/frames.sg"), HTTP2),
            ("http/hpack.sg", include_str!("std/http/hpack.sg"), HTTP2),
            ("http/http2stream.sg", include_str!("std/http/http2stream.sg"), HTTP2),
            ("http/http2.sg", include_str!("std/http/http2.sg"), HTTP_SERVER),
            ("http/http2client.sg", include_str!("std/http/http2client.sg"), HTTP_POOL),
        ],
        types: &["HttpConnection", "HttpRequest", "HttpConnectionBodyReader", "HttpOptions", "Http2Options", "HttpProtocols", "HttpHeaders", "HttpHeaderError", "HttpMethod", "Url", "UrlError", "HttpClientConnection", "HttpClientConnectionOptions", "HttpAnswerHead", "HttpClientError", "HttpConnectError", "HttpClient", "HttpClientOptions", "AddressPolicy", "IConnector", "IHttpClientHandler", "IHttpBodyStream", "NextHandler", "HttpRequestMessage", "HttpBody", "HttpAnswer", "HttpFormContent", "HttpMultipartContent", "HttpServer", "HttpServerOptions", "ListenOptions", "IHttpApplication", "HttpContext", "HttpServerRequest", "HttpBodyReader", "HttpServerResponse", "HttpConnectionInfo", "HttpServerCounters", "HttpFormOptions", "HttpForm", "HttpMultipartReader", "IConnectionMiddleware", "ConnectionContext", "ConnectionNext", "TraceId", "CookieOptions", "SameSite", "HttpWeighed", "AnswerHead", "IAnswerSink", "IAnswerFilter", "HttpEvents"],
    },
    StdModule {
        name: "encoding",
        module: "std.encoding",
        files: &[
            ("encoding/encoding.sg", include_str!("std/encoding/encoding.sg"), ENCODING),
            ("encoding/model.sg", include_str!("std/encoding/model.sg"), MODEL),
            ("encoding/address.sg", include_str!("std/encoding/address.sg"), &[ADDRESS_TEXT]),
        ],
        types: &["Hex", "Base64", "Percent", "EncodingError", "IEncoder", "NameCase", "TypeNames", "SpecialValue", "IDecoder", "ILendingDecoder", "DecodeError", "ValueKind", "SpecialKind", "IValidatable", "Checks"],
    },
    StdModule { name: "commandline", module: "std.commandline", files: &[("commandline/commandline.sg", include_str!("std/commandline/commandline.sg"), COMMAND_LINE)], types: COMMAND_LINE },
    StdModule {
        name: "unicode",
        module: "std.unicode",
        files: &[
            ("unicode/category.sg", include_str!("std/unicode/category.sg"), &["UnicodeCategory"]),
            ("unicode/tables.sg", include_str!("std/unicode/tables.sg"), &["Unicode", "NormalizationForm"]),
            ("unicode/unicode.sg", include_str!("std/unicode/unicode.sg"), &["Unicode", "NormalizationForm"]),
        ],
        types: &["Unicode", "NormalizationForm", "UnicodeCategory"],
    },
    StdModule {
        name: "net",
        module: "std.net",
        files: &[
            ("net/net.sg", include_str!("std/net/net.sg"), &["SocketAddress", "UdpSocket", "Received", "IpNetwork", "SocketReady", "SystemSocket"]),
            ("net/options.sg", include_str!("std/net/options.sg"), &["UdpOptions", "Multicast"]),
        ],
        types: &["SocketAddress", "UdpSocket", "Received", "IpNetwork", "SocketReady", "SystemSocket", "UdpOptions", "Multicast"],
    },
    StdModule { name: "sql", module: "std.sql", files: &[("sql/sql.sg", include_str!("std/sql/sql.sg"), SQL), ("sql/text.sg", include_str!("std/sql/text.sg"), SQL), ("sql/read.sg", include_str!("std/sql/read.sg"), SQL), ("sql/pool.sg", include_str!("std/sql/pool.sg"), SQL)], types: SQL },
    StdModule {
        name: "files",
        module: "std.files",
        files: &[
            ("files/files.sg", include_str!("std/files/files.sg"), &["Directory", "DirectoryEntry", "DirectoryRoot", "DirectoryWalk", "DirectoryWatcher", "FileChange", "FileInfo", "FileKind", "MappedFile", "SeekFrom"]),
            ("files/path.sg", include_str!("std/files/path.sg"), &["Path"]),
        ],
        types: &["Directory", "DirectoryEntry", "DirectoryRoot", "DirectoryWalk", "DirectoryWatcher", "FileChange", "FileInfo", "FileKind", "MappedFile", "SeekFrom", "Path"],
    },
    StdModule {
        name: "os",
        module: "std.os",
        files: &[
            ("os/environment.sg", include_str!("std/os/environment.sg"), &["Environment", "VariableError"]),
            ("os/process.sg", include_str!("std/os/process.sg"), &["Command", "Process", "Pipeline", "ExitStatus", "ProcessError", "ProcessChange"]),
            ("os/signals.sg", include_str!("std/os/signals.sg"), &["Signal", "Signals", "SignalListener"]),
            ("os/terminal.sg", include_str!("std/os/terminal.sg"), &["Terminal", "TerminalSize", "RawMode"]),
        ],
        types: &["Environment", "VariableError", "Command", "Process", "Pipeline", "ExitStatus", "ProcessError", "ProcessChange", "Signal", "Signals", "SignalListener", "Terminal", "TerminalSize", "RawMode"],
    },
    StdModule {
        name: "hash",
        module: "std.hash",
        files: &[
            ("hash/checksum.sg", include_str!("std/hash/checksum.sg"), &["Crc32", "Adler32"]),
            ("hash/hash.sg", include_str!("std/hash/hash.sg"), &["Sha256", "Sha384", "Sha512", "Bytes"]),
            ("hash/hmac.sg", include_str!("std/hash/hmac.sg"), &["Hmac", "HmacSha256", "HmacSha384", "HmacSha512", "Hkdf"]),
        ],
        types: &["Crc32", "Adler32", "Sha256", "Sha384", "Sha512", "Hmac", "HmacSha256", "HmacSha384", "HmacSha512", "Hkdf", "Bytes"],
    },
    StdModule {
        name: "crypto",
        module: "std.crypto",
        files: &[
            ("crypto/crypto.sg", include_str!("std/crypto/crypto.sg"), &["ChaCha20Poly1305", "CryptoError", "Aes128Gcm", "Aes256Gcm", "X25519", "P256", "Signature", "PublicKey", "PrivateKey", "ISigner"]),
            ("crypto/aes.sg", include_str!("std/crypto/aes.sg"), &["Aes128Gcm", "Aes256Gcm"]),
            ("crypto/x25519.sg", include_str!("std/crypto/x25519.sg"), &["X25519"]),
            ("crypto/p256.sg", include_str!("std/crypto/p256.sg"), &["P256", "Signature", "PublicKey", "PrivateKey", "ISigner"]),
            ("crypto/signature.sg", include_str!("std/crypto/signature.sg"), &["Signature", "PublicKey", "PrivateKey", "ISigner"]),
            ("crypto/p384.sg", include_str!("std/crypto/p384.sg"), &["Signature", "PublicKey", "PrivateKey", "ISigner", "P384"]),
            ("crypto/keys.sg", include_str!("std/crypto/keys.sg"), &["PublicKey", "PrivateKey", "ISigner"]),
            ("crypto/rsa.sg", include_str!("std/crypto/rsa.sg"), &["Signature", "PublicKey", "PrivateKey", "ISigner"]),
        ],
        types: &["ChaCha20Poly1305", "CryptoError", "Aes128Gcm", "Aes256Gcm", "X25519", "P256", "P384", "Signature", "PublicKey", "PrivateKey", "ISigner"],
    },
    StdModule {
        name: "tls",
        module: "std.tls",
        files: &[
            ("tls/certificate.sg", include_str!("std/tls/certificate.sg"), &["Certificate", "CertificateError"]),
            ("tls/roots.sg", include_str!("std/tls/roots.sg"), &["Roots", "TlsStream", "TlsServerOptions", "ICertificateSource", "TlsHello", "TlsCertificate", "TlsCertificateFiles"]),
            ("tls/alert.sg", include_str!("std/tls/alert.sg"), &["TlsAlert", "TlsError", "TlsStream", "TlsServerOptions", "ICertificateSource", "TlsHello", "TlsCertificate", "TlsCertificateFiles"]),
            ("tls/stream.sg", include_str!("std/tls/stream.sg"), &["TlsStream", "TlsClientOptions", "TlsVersion", "TlsCipher", "TlsGroup", "TlsServerOptions", "ICertificateSource", "TlsHello", "TlsCertificate", "TlsCertificateFiles", "TlsInfo"]),
            ("tls/server.sg", include_str!("std/tls/server.sg"), &["TlsStream", "TlsServerOptions", "ICertificateSource", "TlsHello", "TlsCertificate", "TlsCertificateFiles"]),
            ("tls/files.sg", include_str!("std/tls/files.sg"), &["TlsCertificateFiles"]),
            ("tls/client.sg", include_str!("std/tls/client.sg"), &["TlsStream", "TlsServerOptions", "ICertificateSource", "TlsHello", "TlsCertificate", "TlsCertificateFiles"]),
            ("tls/records.sg", include_str!("std/tls/records.sg"), &["TlsStream", "TlsServerOptions", "ICertificateSource", "TlsHello", "TlsCertificate", "TlsCertificateFiles"]),
            ("tls/system.sg", include_str!("std/tls/system.sg"), &["TlsStream", "TlsServerOptions", "ICertificateSource", "TlsHello", "TlsCertificate", "TlsCertificateFiles"]),
            ("tls/mozilla.sg", include_str!("std/tls/mozilla.sg"), &["Roots", "TlsStream", "TlsServerOptions", "ICertificateSource", "TlsHello", "TlsCertificate", "TlsCertificateFiles"]),
        ],
        types: &["Certificate", "CertificateError", "ICertificateSource", "Roots", "TlsAlert", "TlsCertificate", "TlsCertificateFiles", "TlsCipher", "TlsClientOptions", "TlsError", "TlsGroup", "TlsHello", "TlsInfo", "TlsServerOptions", "TlsStream", "TlsVersion"],
    },
    // Kept for the modules of `std` (choices 1561 and 3350): a program does not see its types.
    StdModule {
        name: "internal",
        module: "std.internal",
        files: &[
            ("internal/der.sg", include_str!("std/internal/der.sg"), &["DerReader"]),
            ("internal/pem.sg", include_str!("std/internal/pem.sg"), &["Pem"]),
            ("internal/aead.sg", include_str!("std/internal/aead.sg"), &["AesGcmKey", "ChaCha20Poly1305Key"]),
            ("internal/aes.sg", include_str!("std/internal/aes.sg"), &["AesGcmKey"]),
            ("internal/chacha20poly1305.sg", include_str!("std/internal/chacha20poly1305.sg"), &["ChaCha20Poly1305Key"]),
        ],
        types: &["AesGcmKey", "ChaCha20Poly1305Key", "DerReader", "Pem"],
    },
];

const JSON: &[&str] = &["Json", "JsonValue", "JsonObject", "JsonOptions", "JsonError", "JsonErrorKind", "JsonReader", "JsonToken", "JsonText", "JsonWriter", "JsonValueError", "JsonValues", "JsonInPlace"];
const REGEX: &[&str] = &["Regex", "RegexError", "RegexErrorKind", "RegexMatch", "RegexCaptures"];
const HTTP: &[&str] = &["HttpConnection", "HttpRequest", "HttpConnectionBodyReader", "HttpOptions", "Http2Options", "HttpProtocols", "HttpClientConnection", "HttpClient", "HttpServer"];
/// The client's side of a connection (choice 3410), which reads with the helpers of `http.sg`.
const HTTP_CLIENT: &[&str] = &["HttpClientConnection", "HttpClientConnectionOptions", "HttpAnswerHead", "HttpClientError", "HttpConnectError"];
/// The client over a pool of connections (choices 3414 to 3418), over the connection of `client.sg`;
/// the forms and the parts it sends (choices 3483 to 3485) are in `content.sg`.
const HTTP_POOL: &[&str] = &["HttpClient", "HttpClientOptions", "AddressPolicy", "IConnector", "IHttpClientHandler", "IHttpBodyStream", "NextHandler", "HttpRequestMessage", "HttpBody", "HttpAnswer", "HttpFormContent", "HttpMultipartContent"];
/// The server (choices 3423 to 3429), over the reading and the writing of `http.sg`.
/// The forms and the parts of a request (choices 3438 to 3443) come with it: its calls give them;
/// and the frames of HTTP/2 and HPACK (choices 3509 and 3514), which it will speak.
const HTTP_SERVER: &[&str] = &["HttpServer", "HttpServerOptions", "ListenOptions", "IHttpApplication", "HttpContext", "HttpServerRequest", "HttpBodyReader", "HttpServerResponse", "HttpConnectionInfo", "HttpServerCounters", "HttpFormOptions", "HttpForm", "HttpMultipartReader", "IConnectionMiddleware", "ConnectionContext", "ConnectionNext", "TraceId", "CookieOptions", "SameSite", "HttpWeighed", "AnswerHead", "IAnswerSink", "IAnswerFilter", "HttpEvents"];
/// The frames of HTTP/2, HPACK and the streams, which the server and the client both speak.
const HTTP2: &[&str] = &["HttpServer", "HttpServerOptions", "ListenOptions", "IHttpApplication", "HttpContext", "HttpServerRequest", "HttpBodyReader", "HttpServerResponse", "HttpConnectionInfo", "HttpServerCounters", "HttpFormOptions", "HttpForm", "HttpMultipartReader", "HttpClient", "HttpClientOptions", "AddressPolicy", "IConnector", "IHttpClientHandler", "IHttpBodyStream", "NextHandler", "HttpRequestMessage", "HttpBody", "HttpAnswer", "HttpFormContent", "HttpMultipartContent"];
const ENCODING: &[&str] = &["Hex", "Base64", "Percent", "EncodingError"];
const MODEL: &[&str] = &["IEncoder", "NameCase", "TypeNames", "SpecialValue", "IDecoder", "ILendingDecoder", "DecodeError", "ValueKind", "SpecialKind", "IValidatable", "Checks"];
/// What brings the file of the model that writes and reads a `SocketAddress`: a name no program
/// writes, given when a program has both (`add_std`).
const ADDRESS_TEXT: &str = "#SocketAddress";
const COMMAND_LINE: &[&str] = &["CommandLine", "CommandLineArguments", "CommandLineError"];
const SQL: &[&str] = &["Sql", "DbValue", "DbOther", "DbFailure", "DbReadFailure", "DbError", "IDriver", "IConnection", "DbConnection", "DbReader", "DbTransaction", "DbTransactionOptions", "DbIsolation", "SqlText", "DbSource", "DbSourceOptions", "DbSourceStats"];

/// The module inside `std` kept as `module`, `std.json`.
pub fn std_module(module: &str) -> Option<&'static StdModule> {
    STD_MODULES.iter().find(|inner| inner.module == module)
}

/// The module inside `std` that gives the type `name` to a program, as it is kept: `std.json` for
/// `Json`. A module kept for `std` itself gives a program nothing.
pub fn std_module_of_type(name: &str) -> Option<&'static str> {
    std_module_of_type_from("", name)
}

/// The module inside `std` that gives the type `name` to a file of the module `from`: also one
/// kept for `std` (`std.internal`, choices 1561 and 3350) where `from` is a module of `std`.
pub fn std_module_of_type_from(from: &str, name: &str) -> Option<&'static str> {
    STD_MODULES.iter().find(|inner| inner.types.contains(&name) && crate::ast::internal_to(from, inner.module).is_none()).map(|inner| inner.module)
}

/// Whether a module inside `std` is kept for `std`'s own modules, in a folder named `internal`
/// (choice 1561): its types are seen from them alone, and no list of the types of the language
/// has them.
pub fn kept_for_std(inner: &StdModule) -> bool {
    crate::ast::internal_to("", inner.module).is_some()
}

/// The name a type of `std` is kept by, whichever file of it gives the type: `std.Duration`, and
/// `std.files.FileInfo` for a type of a module inside it (choice 2972).
pub fn std_type(name: &str) -> String {
    match std_module_of_type(name) {
        Some(module) => format!("{module}.{name}"),
        None => format!("{STD_MODULE}.{name}"),
    }
}

/// Every type the modules inside `std` give a program.
pub fn std_module_types() -> impl Iterator<Item = &'static str> {
    STD_MODULES.iter().filter(|inner| !kept_for_std(inner)).flat_map(|inner| inner.types.iter().copied())
}

/// The module inside `std` that was the official package at `address` (`sg-lang.org/json`): a
/// `require` line and `sg add` that still name it are told it needs no line (choice 2967).
pub fn std_module_once_at(address: &str) -> Option<&'static StdModule> {
    let name = address.strip_prefix("sg-lang.org/")?;
    STD_MODULES.iter().find(|inner| inner.name == name && !kept_for_std(inner))
}

/// What a line that still takes a module inside `std` as a package is told (choice 2967).
pub fn comes_with_the_language(inner: &StdModule) -> String {
    format!("`{}` comes with the language and is no package: take the line away, and its `local` line and the `use {}` lines of the files; {}", inner.name, inner.name, seen_with_no_line(inner))
}

/// What `sg add` of the address a module inside `std` had as a package is told (choice 2967).
pub fn nothing_to_add(inner: &StdModule) -> String {
    format!("`{}` comes with the language and is no package: there is nothing to add; {}", inner.name, seen_with_no_line(inner))
}

/// The first types of a module inside `std`, and that no line is written for them.
fn seen_with_no_line(inner: &StdModule) -> String {
    let types: Vec<String> = inner.types.iter().take(2).map(|name| format!("`{name}`")).collect();
    format!("{} and its other types are seen from every module", types.join(", "))
}

/// A name as a program writes it, where it is kept with a module that comes with the language in
/// front: `Duration` for `std.Duration`, `Json.parse` for `std.json.Json.parse`. `None` for a name
/// of the program or of a package. The types of the modules inside `std` are written as those of the
/// language's own module are, with no module (choice 2965).
pub fn without_std(full: &str) -> Option<&str> {
    let rest = full.strip_prefix("std.")?;
    Some(match rest.split_once('.') {
        Some((module, name)) if STD_MODULES.iter().any(|inner| inner.name == module) => name,
        _ => rest,
    })
}

/// A text that names types with the module that comes with the language in front, as a program
/// writes them: `List<Json>` for `List<std.json.Json>`.
pub fn plain(text: &str) -> String {
    if !text.contains("std.") {
        return text.to_string();
    }
    STD_MODULES.iter().fold(text.to_string(), |text, inner| text.replace(&format!("{}.", inner.module), "")).replace("std.", "")
}

/// The same for a name of the language's own module alone: `Duration` for `std.Duration`, and
/// `None` for `std.json.Json`, which a module inside `std` declares.
pub fn of_language(full: &str) -> Option<&str> {
    full.strip_prefix("std.").filter(|_| !in_std_module(full))
}

/// Whether the name `full` comes with the compiler: of the language's own module (`std.Writer`) or
/// of a module inside `std` (`std.json.Json.parse`). Both are held to the rules a program meets
/// only where the program calls into them, as `Writer` is (choice 2969): what waits, what needs an
/// operating system and what allocates is told at the program's call, and a function of either that
/// nothing calls is left out.
pub fn of_core(full: &str) -> bool {
    full.starts_with("std.")
}

/// Whether the name `full` is of a module inside `std`: `std.json.Json`, `std.json.Json.parse`.
pub fn in_std_module(full: &str) -> bool {
    full.strip_prefix("std.").and_then(|rest| rest.split_once('.')).is_some_and(|(module, _)| STD_MODULES.iter().any(|inner| inner.name == module))
}

/// Every module inside `std` as it is kept, for the files that reach it: all of them.
fn std_module_names() -> Vec<(String, String)> {
    STD_MODULES.iter().map(|inner| (inner.module.to_string(), inner.module.to_string())).collect()
}

/// How a file of a program with no package writes the names of modules: its own. The modules of
/// the library are among those it reaches, for their types.
pub fn program_map() -> Arc<ModuleMap> {
    static MAP: std::sync::OnceLock<Arc<ModuleMap>> = std::sync::OnceLock::new();
    MAP.get_or_init(|| Arc::new(ModuleMap { prefix: String::new(), packages: std_module_names(), every_package: Arc::new(STD_MODULES.iter().map(|inner| inner.module.to_string()).collect()), language: false })).clone()
}

/// How a file of a module inside `std` writes the names of modules: as a package does, its own
/// module in front, reaching the language's own module and the other modules inside `std`. It
/// is not a file of the language's own module, so the calls only that module makes are refused
/// in it as they are in a package.
fn std_module_map(inner: &StdModule) -> Arc<ModuleMap> {
    Arc::new(ModuleMap { prefix: inner.module.to_string(), packages: std_module_names(), every_package: program_map().every_package.clone(), language: false })
}

/// The functions of the built-in `File` that the language's own module does the work of
/// (`File.info(path)` and `File.createTempPath()` are `FileInfo`'s, and their async versions): a program
/// that names `File` and one of them gets the file of `FileInfo`.
pub const STD_FILE_CALLS: &[&str] = &["info", "exists", "createTempPath", "infoAsync", "existsAsync", "createTempPathAsync", "linkInfo", "linkInfoAsync", "mapRead", "mapReadAsync", "openTemp", "openTempAsync"];

/// `reader.info()` gives a `FileInfo` (1873), and `stream.lockAsync()` is done by `FileLock` (1983): a
/// program that names one and a stream (`File`, which opens one, or `StreamReader` and `StreamWriter`,
/// the types of one it is given) gets the file of `FileInfo`.
pub const STD_READER_CALLS: &[&str] = &["info", "lockAsync", "lockSharedAsync"];

/// The methods of the built-in `TcpStream` that the language's own module does the work of
/// (`stream.remoteAddress()` gives a `SocketAddress`, `stream.setNoDelay(true)` is a call of the
/// system there): a program that names one gets the file of `SocketAddress`.
pub const STD_STREAM_CALLS: &[&str] = &["remoteAddress", "localAddress", "closeSending", "setNoDelay", "setKeepAlive"];

/// The types of the language that are a connection or give one: a program that names one and `split`
/// gets the file of the contracts of a stream, whose code splits a connection.
const STD_CONNECTIONS: &[&str] = &["TcpStream", "TcpListener", "UnixStream", "UnixListener"];

/// The methods of `char` that the language's own module does the work of (`c.category()` gives a
/// `UnicodeCategory`): a program that names one gets its file.
pub const STD_CHAR_CALLS: &[&str] = &["category"];

/// Every type of the language's own module.
/// The methods of the language whose code is a file of `std`, with no type of it named where one is called
/// (`rate.tryToDecimal()` of a `double`, choice 3893): a program that calls one gets the file, as one that names a
/// type of it does.
static STD_METHODS: &[(&str, &str)] = &[("decimal.sg", "tryToDecimal")];

pub fn std_types() -> impl Iterator<Item = &'static str> {
    STD_FILES.iter().flat_map(|(_, _, types)| types.iter().copied())
}

/// The names written in `text` at `span`, those in the code of a `$"..."` too: what the lines
/// after a const or a static of a block name, to tell whether anything uses it (choice 2194).
pub fn names_at(text: &str, span: Span) -> HashSet<String> {
    let mut named = HashSet::new();
    names_within(text, span, 0, &mut named);
    named
}

/// The names in a file from `start` on that may bring a file of `std` (`Sources::add_std`), those
/// in the code of a `$"..."` too (choice 1400): the names written in it, but a type the file
/// declares (`struct Secret`), which its name means in the file unless the module is written in
/// front (`std.Random`, choice 2965), and a word where only a variant stands: after the name of
/// a type (`RootSaid.Next`), where a variant is declared, and in a pattern (`Next =>`,
/// `Created(path) =>`, `is Bytes(_)`, `Start or Scheme =>`). A variant of a file's own that has
/// the name of a type of another module (`HttpBody.Bytes`, `UrlPart.Path`) would bring that
/// module into every program that reads the file (choice 3736). Anything else is taken for a
/// use, so a word is at worst read for nothing.
fn names_brought(text: &str, start: usize, named: &mut HashSet<String>) {
    let span = Span::new(start, text.len());
    let toks = match lex(text, span, false) {
        Ok(toks) => toks,
        Err(_) => crate::lexer::lex_all(text, span, None).0,
    };
    let word = |at: usize, which: &str| matches!(toks.get(at), Some(tok) if matches!(&tok.tok, Tok::Ident(name) if name == which));
    let ident = |at: usize| matches!(toks.get(at), Some(Token { tok: Tok::Ident(_), .. }));
    let declares = |at: usize| matches!(toks[at].tok, Tok::Struct | Tok::Enum) || ["union", "interface", "alias", "distinct"].iter().any(|which| word(at, which));
    let own: HashSet<&str> = (0..toks.len())
        .filter(|&at| declares(at))
        .filter_map(|at| match toks.get(at + 1) {
            Some(Token { tok: Tok::Ident(name), .. }) => Some(name.as_str()),
            _ => None,
        })
        .collect();
    // The `)` of each `(`, and past each token the first that is no `)`: found once, so that a
    // program of calls nested deep is read in a time that grows as its length does.
    let mut matching = vec![usize::MAX; toks.len()];
    let mut opened = Vec::new();
    for (at, tok) in toks.iter().enumerate() {
        match tok.tok {
            Tok::LParen => opened.push(at),
            Tok::RParen => {
                if let Some(open) = opened.pop() {
                    matching[open] = at;
                }
            }
            _ => {}
        }
    }
    let mut past_closers = vec![toks.len(); toks.len() + 1];
    for at in (0..toks.len()).rev() {
        past_closers[at] = if matches!(toks[at].tok, Tok::RParen) { past_closers[at + 1] } else { at };
    }
    // The token after the parentheses that open at `open`, with the `)` of patterns around them.
    let after_parens = |open: usize| match matching[open] {
        usize::MAX => None,
        close => toks.get(past_closers[close + 1]).map(|tok| &tok.tok),
    };
    // The bodies of the enums and unions: from the `{` after their name to the `}` that closes it.
    let mut bodies = Vec::new();
    for at in (0..toks.len()).filter(|&at| matches!(toks[at].tok, Tok::Enum) || word(at, "union")) {
        let Some(open) = (at..toks.len()).find(|&next| matches!(toks[next].tok, Tok::LBrace)) else { continue };
        let mut depth = 0usize;
        for (close, tok) in toks.iter().enumerate().skip(open) {
            match tok.tok {
                Tok::LBrace => depth += 1,
                Tok::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        bodies.push((open, close));
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    let mut depth_in = vec![0usize; toks.len()];
    for &(open, close) in &bodies {
        let mut depth = 0usize;
        for at in open..=close {
            match toks[at].tok {
                Tok::LBrace => depth += 1,
                Tok::RBrace => depth = depth.saturating_sub(1),
                _ => {}
            }
            if depth_in[at] == 0 {
                depth_in[at] = depth;
            }
        }
    }
    for (at, tok) in toks.iter().enumerate() {
        match &tok.tok {
            // Only a type or a variant is skipped: a method's name (`File.readText`) and a
            // function's bring what their calls need.
            Tok::Ident(name) if !name.starts_with(|c: char| c.is_ascii_uppercase()) => {
                named.insert(name.clone());
            }
            Tok::Ident(name) => {
                let before = at.checked_sub(1).map(|back| &toks[back].tok);
                let next = toks.get(at + 1).map(|tok| &tok.tok);
                // The file's own type, but not `std.Random` written beside it (choice 2965).
                if own.contains(name.as_str()) && !matches!(before, Some(Tok::Dot)) {
                    continue;
                }
                // `RootSaid.Next`: a variant after the name of its type.
                let after_type = matches!(before, Some(Tok::Dot)) && at >= 2 && matches!(&toks[at - 2].tok, Tok::Ident(type_name) if type_name.starts_with(|c: char| c.is_ascii_uppercase()));
                // `Bytes(List<byte> bytes)`, `DecodeError = 50`: a variant where its enum or union declares it.
                let declared = depth_in[at] == 1
                    && matches!(before, Some(Tok::LBrace | Tok::Comma | Tok::Newline))
                    && matches!(next, None | Some(Tok::LParen | Tok::Comma | Tok::Assign | Tok::RBrace | Tok::Newline));
                let pattern = matches!(next, Some(Tok::FatArrow | Tok::Or))
                    || (matches!(next, Some(Tok::LParen)) && matches!(after_parens(at + 1), Some(Tok::FatArrow)))
                    || (matches!(before, Some(Tok::Is | Tok::Or)) && !ident(at + 1) && !matches!(next, Some(Tok::Lt | Tok::Question | Tok::LBracket | Tok::Dot)));
                if !(after_type || declared || pattern) {
                    named.insert(name.clone());
                }
            }
            Tok::Interp(parts) => {
                for part in parts {
                    if let Part::Code(code, _) = part {
                        names_within(text, *code, 1, named);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The names of the code at `span`, inside `depth` texts. Texts nested deeper than the parser
/// takes are not looked into (1596): the parser refuses them, and each level lexed again would
/// cost the time of all those inside it and a frame of the stack.
fn names_within(text: &str, span: Span, depth: usize, named: &mut HashSet<String>) {
    // A file that does not read gives the names of what can be read of it (choice 2516): the
    // modules it names are still loaded, for the editor to check the rest of the program.
    let toks = match lex(text, span, depth > 0) {
        Ok(toks) => toks,
        Err(_) if depth == 0 => crate::lexer::lex_all(text, span, None).0,
        Err(_) => return,
    };
    for tok in toks {
        match tok.tok {
            Tok::Ident(name) => {
                named.insert(name);
            }
            Tok::Interp(parts) if depth < crate::parser::MAX_NESTING => {
                for part in parts {
                    if let Part::Code(code, _) = part {
                        names_within(text, code, depth + 1, named);
                    }
                }
            }
            _ => {}
        }
    }
}

pub struct SourceFile {
    /// As it is written in messages.
    pub path: String,
    /// The module the file belongs to; empty for the root.
    pub module: String,
    /// Where the file lies in the text of the program.
    pub start: usize,
    pub end: usize,
    /// Whether the test command runs the `test` blocks of this file.
    pub tested: bool,
    /// How the file writes the names of modules: the package it is in.
    pub map: Arc<ModuleMap>,
    /// Where each of its lines starts, found the first time a place in it is shown.
    lines: std::sync::OnceLock<crate::text::Lines>,
}

/// A package the program uses (choice 1552): from a folder a `local` line gives, or from the
/// cache at the version the lock holds (choice 1571).
pub struct Package {
    /// The name the program's `sg.project` gives it, which is the module of its root files; for
    /// a package only another uses, a name no file can reach (choice 1576).
    pub name: String,
    pub address: String,
    /// The version the lock holds; for one from a folder, the version its line asks for.
    pub version: project::Version,
    pub folder: PathBuf,
    /// The program names it on a `require` line of its own.
    pub named: bool,
    /// The program allows it `unsafe` code (choice 1562).
    pub allows_unsafe: bool,
    pub map: Arc<ModuleMap>,
}

pub struct Sources {
    pub text: String,
    pub files: Vec<SourceFile>,
    /// The folder the modules are looked for in; `None` for a program that is one text.
    root: Option<PathBuf>,
    /// The folders `-L` names (see `Program::lib_dirs`).
    pub lib_dirs: Vec<PathBuf>,
    /// Whether the program is to need nothing of the system it runs on (see `Program::static_program`).
    pub static_program: bool,
    /// How the program's own files write the names of modules.
    map: Arc<ModuleMap>,
    pub packages: Vec<Package>,
    /// The name of the program: its file without `.sg`, or its folder. The C of a build is
    /// written to a file of this name, and a library takes it.
    pub name: String,
    /// The test command keeps only the tests of this name (`sg test --only`, choice 2554).
    pub only_test: Option<String>,
    /// The files `embed` took, from when the program is read into its tree.
    pub embedded: std::sync::Mutex<std::collections::BTreeSet<PathBuf>>,
}

impl Sources {
    /// Whether `module` is the code of a library: the language's own module or a module of a
    /// package, whose functions a panic inside is shown at the call of the program (choice 2285).
    pub fn is_library(&self, module: &str) -> bool {
        module == STD_MODULE || !self.map.package_of(module).is_empty()
    }

    /// A program that is one text.
    pub fn single(src: &str, path: &str) -> Sources {
        let file = SourceFile { path: path.to_string(), module: String::new(), start: 0, end: src.len(), tested: true, map: program_map(), lines: std::sync::OnceLock::new() };
        let name = Path::new(path).file_stem().map_or_else(|| "program".to_string(), |stem| stem.to_string_lossy().into_owned());
        let mut sources = Sources { text: src.to_string(), files: vec![file], root: None, lib_dirs: Vec::new(), static_program: false, map: program_map(), packages: Vec::new(), name, only_test: None, embedded: Default::default() };
        sources.add_std();
        sources
    }

    /// The files that come with the language, after the files of the program: each file of `std`
    /// and of a module inside it when a file names one of its types, of the program or of one
    /// read before (a `ZipReader` names `Unicode`, a `FileInfo` a `DateTime`), until nothing more
    /// is named.
    fn add_std(&mut self) {
        let mut named = HashSet::new();
        for file in &self.files {
            names_brought(&self.text[..file.end], file.start, &mut named);
        }
        let mut taken: Vec<Vec<bool>> = STD_MODULES.iter().map(|inner| vec![false; inner.files.len()]).collect();
        let mut added = vec![false; STD_FILES.len()];
        let maps: Vec<Arc<ModuleMap>> = STD_MODULES.iter().map(std_module_map).collect();
        loop {
            let mut more = false;
            if named.contains("File") && STD_FILE_CALLS.iter().any(|name| named.contains(*name)) {
                named.insert("FileInfo".to_string());
            }
            if STD_READER_CALLS.iter().any(|name| named.contains(*name)) && (named.contains("File") || named.contains("StreamReader") || named.contains("StreamWriter")) {
                named.insert("FileInfo".to_string());
            }
            if STD_STREAM_CALLS.iter().any(|name| named.contains(*name)) {
                named.insert("SocketAddress".to_string());
            }
            // `stream.split()` of a connection gives the halves of its contract (choice 4336). A text
            // has a `split` too, so a program that names no connection does without the file.
            if named.contains("split") && STD_CONNECTIONS.iter().any(|name| named.contains(*name)) {
                named.insert("StreamHalves".to_string());
            }
            if STD_CHAR_CALLS.iter().any(|name| named.contains(*name)) {
                named.insert("UnicodeCategory".to_string());
            }
            // A type that names `IEncodable` or `IDecodable` is written or read through the model of
            // `std.encoding` (choices 3190, 3212).
            if named.contains("IEncodable") || named.contains("IDecodable") {
                named.insert("IEncoder".to_string());
            }
            // The text of a `SocketAddress` is written and read by functions of the model that are a
            // file of their own, read only when the program has both (choice 3217).
            if named.contains("SocketAddress") && named.contains("IEncoder") {
                named.insert(ADDRESS_TEXT.to_string());
            }
            for (at, inner) in STD_MODULES.iter().enumerate() {
                for (part, (_, text, types)) in inner.files.iter().enumerate() {
                    if !taken[at][part] && types.iter().any(|name| named.contains(*name)) {
                        taken[at][part] = true;
                        more = true;
                        names_brought(text, 0, &mut named);
                    }
                }
            }
            for (at, (file, text, types)) in STD_FILES.iter().enumerate() {
                let called = STD_METHODS.iter().any(|(of, method)| of == file && named.contains(*method));
                if !added[at] && (called || types.iter().any(|name| named.contains(*name))) {
                    added[at] = true;
                    more = true;
                    names_brought(text, 0, &mut named);
                }
            }
            if !more {
                break;
            }
        }
        // In an order of their own, and not the one they were named in: a type the program names
        // for the first time then moves none of what it had.
        for (at, inner) in STD_MODULES.iter().enumerate() {
            for (file, text, _) in inner.files.iter().zip(&taken[at]).filter(|(_, taken)| **taken).map(|(file, _)| file) {
                self.add(format!("<built-in>/std/{file}"), inner.module, text, false, maps[at].clone());
            }
        }
        for (file, text, _) in STD_FILES.iter().zip(&added).filter(|(_, added)| **added).map(|(file, _)| file) {
            self.add(format!("<built-in>/std/{file}"), STD_MODULE, text, false, std_map());
        }
    }

    fn add(&mut self, path: String, module: &str, text: &str, tested: bool, map: Arc<ModuleMap>) -> usize {
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        let start = self.text.len();
        self.text.push_str(text);
        self.files.push(SourceFile { path, module: module.to_string(), start, end: self.text.len(), tested, map, lines: std::sync::OnceLock::new() });
        self.files.len() - 1
    }

    pub fn file_at(&self, offset: usize) -> &SourceFile {
        // The files lie one after another in the text.
        self.files.get(self.files.partition_point(|file| file.end < offset)).unwrap_or_else(|| self.files.last().expect("a program has a file"))
    }

    /// Whether a byte of the program is in the language's own module or in a module inside it.
    pub fn in_std(&self, offset: usize) -> bool {
        names_std(&self.file_at(offset).module)
    }

    /// Gives all that was read of the program to `add`, for the sum a build is known by (`unchanged.rs`). A field that comes here has
    /// to be taken in, or said not to count, before this compiles.
    pub(crate) fn told(&self, add: &mut impl FnMut(&[u8])) {
        let Sources { text, files, root, lib_dirs, static_program, map, packages, name, only_test, embedded: _ } = self;
        add(format!("{root:?} {lib_dirs:?} {static_program} {map:?} {name:?} {only_test:?}").as_bytes());
        for Package { name, address, version, folder, named, allows_unsafe, map } in packages {
            add(format!("{name:?} {address:?} {version:?} {folder:?} {named} {allows_unsafe} {map:?}").as_bytes());
        }
        for SourceFile { path, module, start, end, tested, map: _, lines: _ } in files {
            add(format!("{path:?} {module:?} {tested}").as_bytes());
            // Those of `std` are the same as long as `sg` is.
            if !names_std(module) {
                add(&text.as_bytes()[*start..*end]);
            }
        }
    }

    /// The file a byte of the program is in, as messages write it, and its line, counted from 1.
    pub fn file_line(&self, offset: usize) -> (&str, usize) {
        let file = self.file_at(offset);
        let text = &self.text[file.start..file.end];
        let at = offset.clamp(file.start, file.end) - file.start;
        (&file.path, file.lines.get_or_init(|| crate::text::Lines::of(text)).line_at(text.len(), at).0 + 1)
    }

    /// Location, source line and a marker under the span, in the file the span is in.
    pub fn snippet(&self, span: Span) -> String {
        let file = self.file_at(span.start);
        let start = span.start.clamp(file.start, file.end) - file.start;
        let end = span.end.clamp(file.start, file.end) - file.start;
        let text = &self.text[file.start..file.end];
        crate::diag::snippet_in(Span::new(start, end), text, &file.path, file.lines.get_or_init(|| crate::text::Lines::of(text)))
    }

    /// The files of SG beside the program's file that were not read, when the program is one file
    /// of a folder that has others (`sg shop/main.sg`, where `shop/prices.sg` is; choice 2242):
    /// each named as `load` names it, with its text, and the folder as written. A file beside is
    /// written as the program's file is, with the same separator (`shop/main.sg` gives
    /// `shop/prices.sg` on Windows too).
    pub fn beside(&self) -> (String, Vec<(String, String)>) {
        let Some(root) = self.root.as_ref() else { return (String::new(), Vec::new()) };
        let own: Vec<&str> = self.files.iter().filter(|file| file.module.is_empty()).map(|file| file.path.as_str()).collect();
        let read: HashSet<std::ffi::OsString> = own.iter().filter_map(|path| Path::new(path).file_name().map(|name| name.to_os_string())).collect();
        // The folder as the program's file writes it, up to and with its last separator.
        let written = own.first().and_then(|path| Some(path.strip_suffix(Path::new(path).file_name()?.to_str()?)?.to_string()));
        let base = if root == Path::new(".") { PathBuf::new() } else { root.clone() };
        let files = sg_files(root)
            .into_iter()
            .filter_map(|file| file.file_name().map(|name| name.to_os_string()))
            .filter(|name| !read.contains(name))
            .filter_map(|name| {
                let path = match (&written, name.to_str()) {
                    (Some(folder), Some(name)) => format!("{folder}{name}"),
                    _ => base.join(&name).to_string_lossy().into_owned(),
                };
                crate::reading::source(Path::new(&path), Some(root)).ok().map(|text| (path, text))
            })
            .collect();
        (root.to_string_lossy().into_owned(), files)
    }

    /// The same program with the modules no file names read in after it, so every position
    /// stays where it was. `None` if there is no such module. This is how the hint for a name
    /// that was not found can say which `use` line is missing.
    pub fn with_every_module(&self) -> Option<Sources> {
        let root = self.root.as_ref()?;
        let mut modules = Vec::new();
        modules_under(root, "", &mut modules);
        modules.retain(|module| !self.files.iter().any(|file| file.module == *module));
        if modules.is_empty() {
            return None;
        }
        let files = self.files.iter().map(|file| SourceFile { path: file.path.clone(), module: file.module.clone(), map: file.map.clone(), start: file.start, end: file.end, tested: file.tested, lines: std::sync::OnceLock::new() }).collect();
        let mut all = Sources { text: self.text.clone(), files, root: None, lib_dirs: self.lib_dirs.clone(), static_program: self.static_program, map: self.map.clone(), packages: Vec::new(), name: self.name.clone(), only_test: self.only_test.clone(), embedded: Default::default() };
        // Named as `load` names them: without `./` in front.
        let base = if root == Path::new(".") { PathBuf::new() } else { root.clone() };
        for module in modules {
            let folder = module.split('.').fold(base.clone(), |folder, part| folder.join(part));
            for file in sg_files(&folder) {
                let text = crate::reading::source(&file, Some(root)).ok()?;
                all.add(file.to_string_lossy().into_owned(), &module, &text, false, self.map.clone());
            }
        }
        Some(all)
    }
}

/// Each folder of `module` is there under `base` with its name written as the module writes it:
/// on a system whose names ignore case (macOS, Windows), `Hex.encode` of the language's own
/// `Hex` is not the folder `hex`.
fn spelled_as(base: &Path, module: &str) -> bool {
    let mut dir = base.to_path_buf();
    for part in module.split('.') {
        // Most names asked for are of no folder at all (`File.read`), which one question tells:
        // the folder is listed, for how its name is written, only when there is one (choice 2645).
        if !dir.join(part).is_dir() {
            return false;
        }
        let listed = if dir.as_os_str().is_empty() { Path::new(".") } else { dir.as_path() };
        let found = match std::fs::read_dir(listed) {
            Ok(entries) => entries.flatten().any(|entry| entry.file_name() == part && entry.path().is_dir()),
            Err(_) => false,
        };
        if !found {
            return false;
        }
        dir = dir.join(part);
    }
    true
}

fn sg_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(entries) => entries.flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|ext| ext == "sg") && path.is_file()).collect(),
        Err(_) => Vec::new(),
    };
    files.sort();
    files
}

/// The folders under `dir` that hold source files, as module names, with the folders inside
/// them. A folder reached again through a link (`a` -> `.`) is passed over: it is walked once,
/// by the first name it is found by (1596).
fn modules_under(dir: &Path, prefix: &str, found: &mut Vec<String>) {
    let mut walked = HashSet::new();
    let Ok(root) = std::fs::canonicalize(if dir.as_os_str().is_empty() { Path::new(".") } else { dir }) else { return };
    walked.insert(root.clone());
    modules_walk(dir, prefix, found, &mut walked, &root);
}

/// The same under `dir`; a folder a link leads out of `root` to is passed over (choice 2606).
fn modules_walk(dir: &Path, prefix: &str, found: &mut Vec<String>, walked: &mut HashSet<PathBuf>, root: &Path) {
    let mut folders: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(entries) => entries.flatten().map(|entry| entry.path()).filter(|path| path.is_dir()).collect(),
        Err(_) => return,
    };
    folders.sort();
    for folder in folders {
        if !std::fs::canonicalize(&folder).is_ok_and(|real| real.starts_with(root) && walked.insert(real)) {
            continue;
        }
        let Some(name) = folder.file_name().and_then(|name| name.to_str()) else { continue };
        if !is_module_name(name) || is_project(&folder) {
            continue;
        }
        let module = if prefix.is_empty() { name.to_string() } else { format!("{prefix}.{name}") };
        if !sg_files(&folder).is_empty() {
            found.push(module.clone());
        }
        modules_walk(&folder, &module, found, walked, root);
    }
}

/// The modules `name` could be meant as in a file of `module`: under it, then under each module
/// it is inside, the closest first (`stock.units` for `units` in `stock`).
pub fn inner_modules(module: &str, name: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut prefix = module;
    while !prefix.is_empty() {
        found.push(format!("{prefix}.{name}"));
        prefix = prefix.rfind('.').map_or("", |at| &prefix[..at]);
    }
    found
}

/// A folder with an `sg.project` of its own is a project, not a module of the one around it, as
/// a folder with a `go.mod` is in Go: a package kept inside the program's folder is read as a
/// package, by its `local` line.
fn is_project(folder: &Path) -> bool {
    folder.join(project::FILE).is_file()
}

/// A folder is a module only if its name can be written in the language, and is not the name of
/// one of its types (choice 1591).
fn is_module_name(name: &str) -> bool {
    if name == STD_MODULE || crate::check::is_language_type(name) || is_std_name(name) {
        return false;
    }
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The words in front of a name that do not declare it: `share x`, `await t`, `lock x as c`.
const NOT_DECLARING: &[&str] = &[
    "share", "weak", "shared", "checked", "locked", "lock", "await", "async", "raw", "unsafe", "extern", "export", "atomic", "vector", "const", "static", "alias", "distinct", "flags", "using", "not", "when", "take",
];

/// The variables declared so far in the blocks open at a point of a file, as far as the words
/// show them (choice 2215): `var x`, `Point x`, `List<int> x`, `int? x`, a parameter, `for x in`
/// and `as x`. A name in front of a dot that is one of them is that variable, which wins over a
/// module (see "Which name wins"), so no folder is read for it. A declaration the words do not
/// show (the names of a pattern) leaves the name a module, as before.
struct Declared {
    /// One set for each block open, with whether it is the body of a struct or an enum, where
    /// `int x` is a field and declares no variable.
    blocks: Vec<(HashSet<String>, bool)>,
    /// The parameters of the function being written, for the block that opens it.
    params: HashSet<String>,
    /// A `struct` or an `enum` was written, and its body has not opened yet.
    type_ahead: bool,
    parens: usize,
}

impl Declared {
    fn new() -> Declared {
        Declared { blocks: Vec::new(), params: HashSet::new(), type_ahead: false, parens: 0 }
    }

    fn holds(&self, name: &str) -> bool {
        self.blocks.iter().any(|(names, _)| names.contains(name))
    }

    /// Where no block of code is open: the top of a file, or the body of a type.
    fn outside_code(&self) -> bool {
        self.blocks.last().is_none_or(|(_, body)| *body)
    }

    /// Looks at the token at `i`, after the ones before it.
    fn see(&mut self, toks: &[crate::lexer::Token], i: usize) {
        match &toks[i].tok {
            Tok::Struct | Tok::Enum => self.type_ahead = true,
            Tok::LBrace => {
                let body = std::mem::take(&mut self.type_ahead);
                let names = if body { HashSet::new() } else { std::mem::take(&mut self.params) };
                self.blocks.push((names, body));
            }
            Tok::RBrace => {
                self.blocks.pop();
            }
            Tok::LParen => self.parens += 1,
            Tok::RParen => self.parens = self.parens.saturating_sub(1),
            Tok::Newline if self.parens == 0 && self.outside_code() => self.params.clear(),
            Tok::Ident(name) if i > 0 && declares(toks, i) => {
                if self.outside_code() {
                    if self.parens > 0 {
                        self.params.insert(name.clone());
                    }
                } else if let Some((names, _)) = self.blocks.last_mut() {
                    names.insert(name.clone());
                }
            }
            _ => {}
        }
    }
}

/// Whether the name at `i` is declared there by the words before it.
fn declares(toks: &[crate::lexer::Token], i: usize) -> bool {
    if matches!(toks.get(i + 1).map(|tok| &tok.tok), Some(Tok::Dot | Tok::LParen)) {
        return false;
    }
    match &toks[i - 1].tok {
        Tok::Var | Tok::For => true,
        Tok::Ident(word) if word == "as" => true,
        Tok::Ident(word) => !NOT_DECLARING.contains(&word.as_str()),
        Tok::Gt | Tok::Question | Tok::Star | Tok::RBracket => true,
        _ => false,
    }
}

/// The modules a file names: after `use`, or in front of a dot (`billing.Line`). Every chain of
/// names is tried; whether a folder of that name exists is asked by the caller. A name in front
/// of a dot that a variable declared before it in an open block has is not a module.
fn named_paths(text: &str, range: Span) -> Vec<String> {
    let Ok(toks) = lex(text, range, false) else { return Vec::new() };
    let mut paths = Vec::new();
    let mut declared = Declared::new();
    let mut i = 0;
    while i < toks.len() {
        declared.see(&toks, i);
        let Tok::Ident(first) = &toks[i].tok else {
            i += 1;
            continue;
        };
        let after_use = i > 0 && toks[i - 1].tok == Tok::Use;
        if !after_use && declared.holds(first) {
            i += 1;
            continue;
        }
        let mut chain = vec![first.as_str()];
        i += 1;
        while i + 1 < toks.len() && toks[i].tok == Tok::Dot {
            let Tok::Ident(next) = &toks[i + 1].tok else { break };
            chain.push(next);
            i += 2;
        }
        // The last name of `billing.Line` is what is taken from the module; after `use` the
        // whole chain is the module.
        // A chain longer than a program may nest is an error of the parser; its paths are not
        // all tried, which would take memory as the square of its length.
        let longest = if after_use { chain.len() } else { chain.len() - 1 }.min(crate::parser::MAX_NESTING);
        let mut path = String::new();
        for name in &chain[..longest] {
            if !path.is_empty() {
                path.push('.');
            }
            path.push_str(name);
            paths.push(path.clone());
        }
    }
    paths
}

/// The name of the program a path holds: the file without `.sg`, or the folder, as the
/// folder is called even when the path is `.`.
pub fn program_name(path: &Path) -> String {
    let path = if path.is_dir() { std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()) } else { path.to_path_buf() };
    path.file_stem().map(crate::names::text_of_os).unwrap_or_else(|| "library".to_string())
}

/// Reads the program at `path`. A file is a program of one file: it is the root module alone.
/// A folder is a program whose root module is every file in it. The folders next to the root
/// files are the modules; one is read when a file names it. With `every_module` all of them
/// are read and their tests run: that is what the test command does with a folder.
pub fn load(path: &Path, every_module: bool) -> Result<Sources, String> {
    load_over(path, every_module, &HashMap::new())
}

/// The same, where a file `open` has is read from there and not from the disk: the text an
/// editor holds and has not saved (`sg lsp`, choice 1372).
pub fn load_over(path: &Path, every_module: bool, open: &HashMap<PathBuf, String>) -> Result<Sources, String> {
    let shown = |path: &Path| path.to_string_lossy().into_owned();
    // A file found in a folder lies in the folder of the program or of the package it is in, also
    // where a link leads (choice 2606); the file the command names is read where it is.
    let read = |path: &Path, within: Option<&Path>| match open.get(path) {
        Some(text) => Ok(text.clone()),
        None => crate::reading::source(path, within),
    };
    let mut sources = Sources { text: String::new(), files: Vec::new(), root: None, lib_dirs: Vec::new(), static_program: false, map: program_map(), packages: Vec::new(), name: program_name(path), only_test: None, embedded: Default::default() };
    let (root, root_files) = if path.is_dir() {
        let files = sg_files(path);
        if files.is_empty() {
            return Err(format!("there is no `.sg` file in {}", shown(path)));
        }
        (path.to_path_buf(), files)
    } else {
        (path.parent().map(Path::to_path_buf).unwrap_or_default(), vec![path.to_path_buf()])
    };
    // `sg main.sg`: the modules are looked for in the current folder, and their files are named
    // as the main file is, `stock/product.sg` and not `./stock/product.sg` (choice 1401).
    let base = root.clone();
    let root = if root.as_os_str().is_empty() { PathBuf::from(".") } else { root };
    sources.root = Some(root.clone());
    if let Some(project) = project::read(&root)? {
        sources.packages = packages(&project, &base)?;
        let every: Arc<Vec<String>> = Arc::new(sources.packages.iter().map(|package| package.name.clone()).chain(STD_MODULES.iter().map(|inner| inner.module.to_string())).collect());
        sources.map = Arc::new(ModuleMap { prefix: String::new(), packages: sources.packages.iter().filter(|package| package.named).map(|package| (package.name.clone(), package.name.clone())).chain(std_module_names()).collect(), every_package: every.clone(), language: false });
        for package in &mut sources.packages {
            Arc::get_mut(&mut package.map).expect("not shared yet").every_package = every.clone();
        }
    }
    // A folder of modules named as a type of the language would take the calls of the type
    // (`Hex.encode`) in the program (choice 1591); the other names its own module keeps are
    // refused too, `Entropy` and `LogFrom` (choice 2636).
    for folder in std::iter::once(&base).chain(sources.packages.iter().map(|package| &package.folder)) {
        if let Some(found) = folder_named_as_a_type(folder) {
            let name = found.file_name().and_then(|name| name.to_str()).unwrap_or("");
            if !crate::check::is_language_type(name) {
                return Err(format!("the folder {} has a name the language's own module keeps, and a folder of modules cannot have it: name it otherwise", shown(&found)));
            }
            return Err(format!("the folder {} has the name of a type of the language, and a folder of modules cannot have it: name it otherwise", shown(&found)));
        }
    }
    let named = !path.is_dir();
    for file in root_files {
        let within = if named { None } else { Some(base.as_path()) };
        sources.add(shown(&file), "", &read(&file, within)?, true, sources.map.clone());
    }

    // The folder a module is in, and how its files write the names of modules.
    let own_map = sources.map.clone();
    let places: Vec<(String, PathBuf, Arc<ModuleMap>)> = sources.packages.iter().map(|package| (package.name.clone(), package.folder.clone(), package.map.clone())).collect();
    // The folder of a module, how its files write the names of modules, and the folder of the
    // program or package it is in, which its files lie in.
    let folder_of = |module: &str| -> Option<(PathBuf, Arc<ModuleMap>, PathBuf)> {
        let package = own_map.package_of(module);
        let (mut folder, map, rest) = match places.iter().find(|(name, _, _)| name == package && !package.is_empty()) {
            Some((_, folder, map)) => (folder.clone(), map.clone(), module[package.len()..].trim_start_matches('.')),
            None => (base.clone(), own_map.clone(), module),
        };
        let owner = folder.clone();
        if !rest.is_empty() {
            if !rest.split('.').all(is_module_name) || !spelled_as(&folder, rest) {
                return None;
            }
            for part in rest.split('.') {
                folder = folder.join(part);
                if is_project(&folder) {
                    return None;
                }
            }
        }
        Some((folder, map, owner))
    };
    let mut wanted: Vec<String> = Vec::new();
    if every_module && path.is_dir() {
        modules_under(&root, "", &mut wanted);
    }
    let mut asked: HashMap<String, Option<(PathBuf, Arc<ModuleMap>, PathBuf)>> = HashMap::new();
    let mut loaded: HashSet<String> = HashSet::new();
    let mut scanned = 0;
    loop {
        // What the files read so far name.
        while scanned < sources.files.len() {
            let file = &sources.files[scanned];
            let mut exists = |module: &str| {
                asked.entry(module.to_string()).or_insert_with(|| folder_of(module).filter(|(folder, _, _)| !sg_files(folder).is_empty())).is_some()
            };
            for written in named_paths(&sources.text, Span::new(file.start, file.end)) {
                let module = file.map.full(&written);
                // A module of a package the file's own does not name is not read: the checker
                // says there is no such module.
                if !file.map.reaches(&module) {
                    continue;
                }
                // A module inside `std` is no folder: its files come with the compiler, when
                // one of its types is named.
                if names_std(&module) {
                    continue;
                }
                if exists(&module) {
                    wanted.push(module);
                    continue;
                }
                // `use units` in `stock/` where `stock/units/` is: that module is read too, so
                // that the checker can say it is `use stock.units` (choice 1401).
                if let Some(inside) = inner_modules(&file.module, &written).into_iter().find(|inside| exists(inside)) {
                    wanted.push(inside);
                }
            }
            scanned += 1;
        }
        if wanted.is_empty() {
            break;
        }
        let module = wanted.remove(0);
        if !loaded.insert(module.clone()) {
            continue;
        }
        let Some((folder, map, owner)) = asked.get(&module).cloned().flatten().or_else(|| folder_of(&module)) else { continue };
        let own = map.prefix.is_empty();
        for file in sg_files(&folder) {
            sources.add(shown(&file), &module, &read(&file, Some(&owner))?, every_module && own, map.clone());
        }
    }
    sources.add_std();
    Ok(sources)
}

/// The packages the program uses: those its `sg.project` names, each from the folder its
/// `local` line gives or from the cache at the version `sg.lock` holds, and those they use in
/// turn, which the program need not name (choice 1576). The lock is only read here: one that
/// does not fit `sg.project` stops the program, and `sg lock` writes it again (choice 1580).
fn packages(project: &Project, base: &Path) -> Result<Vec<Package>, String> {
    struct Found {
        name: String,
        address: String,
        version: project::Version,
        from_lock: bool,
        named: bool,
        allows_unsafe: bool,
        folder: PathBuf,
        own: Project,
    }
    let at = |line: usize| format!("{}:{line}", project.path.display());
    let project_folder = project.path.parent().map(Path::to_path_buf).unwrap_or_default();
    let lock = fetch::read_lock(&project_folder)?;
    let lock_path = project_folder.join(fetch::LOCK);
    let locked = |address: &str, major: u64| lock.iter().find(|entry| entry.address == address && entry.version.major == major);
    // The `sg.project` of a package, which says its address (choice 1565).
    let own_project = |folder: &Path, address: &str, place: &str| -> Result<Project, String> {
        let Some(own) = project::read(folder)? else {
            return Err(format!("{place}: {} has no `{}`, which every package has, with its `package` line", folder.display(), project::FILE));
        };
        match &own.package {
            Some(said) if *said == address => Ok(own),
            Some(said) => Err(format!("{place}: the package in {} is {said}, and the line asks for {address}", folder.display())),
            None => Err(format!("{}: the `{}` of a package says where it is fetched from: `package {address}`", own.path.display(), project::FILE)),
        }
    };
    let mut found: Vec<Found> = Vec::new();
    for require in &project.requires {
        if let Some(inner) = std_module_once_at(&require.address) {
            return Err(format!("{}: {}", at(require.line), comes_with_the_language(inner)));
        }
        if holds_modules(base, &require.name) {
            return Err(format!("{}: the folder `{}` beside the program has the name of the package `{}`: one of them is named otherwise", at(require.line), require.name, require.name));
        }
        let (folder, version, from_lock, place) = match project.locals.iter().find(|local| local.name == require.name) {
            Some(local) => {
                let folder = cleaned(&project_folder.join(&local.folder));
                if !folder.is_dir() {
                    return Err(format!("{}: there is no folder {} for the package `{}`", at(local.line), folder.display(), require.name));
                }
                (folder, require.version, false, at(local.line))
            }
            None => {
                let Some(entry) = locked(&require.address, require.version.major) else {
                    return Err(format!("{}: {} has no {} {}: {}", at(require.line), lock_path.display(), require.address, require.version, fetch::LOCK_AGAIN));
                };
                if entry.version < require.version {
                    return Err(format!("{}: {} has {} {}, older than the {} the line asks for: {}", at(require.line), lock_path.display(), entry.address, entry.version, require.version, fetch::LOCK_AGAIN));
                }
                let (_, folder) = fetch::fetched(&entry.address, entry.version, Some(&entry.sum)).map_err(|error| format!("{}: {error}", at(require.line)))?;
                (folder, entry.version, true, at(require.line))
            }
        };
        let own = own_project(&folder, &require.address, &place)?;
        found.push(Found { name: require.name.clone(), address: require.address.clone(), version, from_lock, named: true, allows_unsafe: require.allows_unsafe, folder, own });
    }
    // The packages they use, which the program does not name: from the lock, under a name no
    // file can reach, as `utf_1`.
    let mut taken: Vec<String> = found.iter().map(|package| package.name.clone()).collect();
    let mut next = 0;
    while next < found.len() {
        let user = found[next].name.clone();
        let own_path = found[next].own.path.clone();
        let wanted: Vec<(String, project::Version, usize)> = found[next].own.requires.iter().map(|needed| (needed.address.clone(), needed.version, needed.line)).collect();
        for (address, version, line) in wanted {
            let place = format!("{}:{line}", own_path.display());
            let too_old = |have: project::Version| format!("{place}: the package `{user}` uses {address} {version}, and {} has {have}: {}", lock_path.display(), fetch::LOCK_AGAIN);
            if let Some(other) = found.iter().find(|other| other.address == address && other.version.major == version.major) {
                if other.from_lock && other.version < version {
                    return Err(too_old(other.version));
                }
                continue;
            }
            let Some(entry) = locked(&address, version.major) else {
                return Err(format!("{place}: the package `{user}` uses {address} {version}, which {} does not have: {}", lock_path.display(), fetch::LOCK_AGAIN));
            };
            if entry.version < version {
                return Err(too_old(entry.version));
            }
            let (_, folder) = fetch::fetched(&entry.address, entry.version, Some(&entry.sum)).map_err(|error| format!("{place}: {error}"))?;
            let own = own_project(&folder, &address, &place)?;
            let stem = format!("{}_{}", project::suggested(address.rsplit('/').next().unwrap_or(&address)), version.major);
            let mut name = stem.clone();
            let mut count = 2;
            while taken.contains(&name) || holds_modules(base, &name) {
                name = format!("{stem}_{count}");
                count += 1;
            }
            taken.push(name.clone());
            found.push(Found { name, address, version: entry.version, from_lock: true, named: false, allows_unsafe: false, folder, own });
        }
        next += 1;
    }
    for entry in &lock {
        if !found.iter().any(|package| package.address == entry.address && package.version.major == entry.version.major) {
            return Err(format!("{}: {} {} is used by nothing: {}", lock_path.display(), entry.address, entry.version, fetch::LOCK_AGAIN));
        }
    }
    let mut packages = Vec::new();
    for package in &found {
        let mut names = Vec::new();
        for needed in &package.own.requires {
            let given = found.iter().find(|other| other.address == needed.address && other.version.major == needed.version.major).expect("every package used is found");
            if holds_modules(&package.folder, &needed.name) {
                return Err(format!("{}:{}: the folder `{}` of the package has the name of the package it uses: one of them is named otherwise", package.own.path.display(), needed.line, needed.name));
            }
            names.push((needed.name.clone(), given.name.clone()));
        }
        names.extend(std_module_names());
        let map = Arc::new(ModuleMap { prefix: package.name.clone(), packages: names, every_package: Arc::default(), language: false });
        packages.push(Package {
            name: package.name.clone(),
            address: package.address.clone(),
            version: package.version,
            folder: package.folder.clone(),
            named: package.named,
            allows_unsafe: package.allows_unsafe,
            map,
        });
    }
    Ok(packages)
}

/// A folder in `base` with source files in it or below it, named as a type of the language or
/// with another name its own module keeps.
fn folder_named_as_a_type(base: &Path) -> Option<PathBuf> {
    let listed = if base.as_os_str().is_empty() { Path::new(".") } else { base };
    let mut found: Vec<PathBuf> = std::fs::read_dir(listed).ok()?.flatten().filter(|entry| entry.file_name().to_str().is_some_and(|name| crate::check::is_language_type(name) || is_std_name(name))).map(|entry| base.join(entry.file_name())).collect();
    found.sort();
    found.into_iter().find(|folder| {
        if !folder.is_dir() || is_project(folder) {
            return false;
        }
        let mut below = Vec::new();
        modules_under(folder, "x", &mut below);
        !sg_files(folder).is_empty() || !below.is_empty()
    })
}

/// Whether the folder `name` under `base` holds modules: source files, in it or below it.
fn holds_modules(base: &Path, name: &str) -> bool {
    if !spelled_as(base, name) {
        return false;
    }
    let folder = base.join(name);
    let mut below = Vec::new();
    modules_under(&folder, name, &mut below);
    !sg_files(&folder).is_empty() || !below.is_empty()
}

/// A path with `.` and the `..` that follow a name taken away, as Go's `filepath.Clean` does:
/// `shop/../lib/xml` is `lib/xml`, so the files of a package are named as the reader sees them.
pub(crate) fn cleaned(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out: Vec<Component> = Vec::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if matches!(out.last(), Some(Component::Normal(_))) => {
                out.pop();
            }
            Component::ParentDir if matches!(out.last(), Some(Component::RootDir | Component::Prefix(_))) => {}
            other => out.push(other),
        }
    }
    out.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bytes a text of JSON is read in place from refuse a write before what they have lent
    /// (choice 3299). No program reaches the check, since the type has no name outside `std` and
    /// the decoder over it never writes there, so a file of tests is added to `std.json` here.
    #[test]
    fn bytes_read_in_place_are_not_written_where_they_were_lent() {
        let probe = "test \"written from where what was lent ends\" {
    var body = List<byte> { 1, 2, 3, 4, 5, 6 }
    var data = List<byte> { 9, 9 }
    var front = InPlaceBytes { bytes = ref body, view = body[..], lent = 0 }
    front.write(0, data)
    assert(front.lend(1, 4).length() == 3)
    front.write(4, data)
    var now = front.all()
    assert(now[0] == 9 && now[3] == 4 && now[4] == 9 && now[5] == 9)
}

test \"written before it\" {
    var body = List<byte> { 1, 2, 3, 4, 5, 6 }
    var data = List<byte> { 9, 9 }
    var front = InPlaceBytes { bytes = ref body, view = body[..], lent = 0 }
    assert(front.lend(1, 4).length() == 3)
    front.write(3, data)
}
";
        let mut sources = Sources::single("void main() {\n    _ = Json.parse(\"1\")\n}\n", "probe.sg");
        let json = STD_MODULES.iter().find(|inner| inner.name == "json").expect("std has json");
        sources.add("<built-in>/std/json/probe.sg".to_string(), json.module, probe, true, std_module_map(json));
        let mut out = Vec::new();
        let passed = match crate::test_sources(&sources, &mut out) {
            Ok(passed) => passed,
            Err(crate::Stop::Errors(found)) => panic!("{}", found.render_in(&sources)),
            Err(_) => panic!("the tests stop"),
        };
        let said = String::from_utf8(out).expect("text");
        assert!(!passed, "{said}");
        assert!(said.starts_with("ok    std.json: written from where what was lent ends\nFAIL  std.json: written before it\n"), "{said}");
        assert!(said.contains("panic: bytes read in place are written at 3, before 4, where what was lent ends: a mistake of std, not of the program\n"), "{said}");
    }

    /// The nonce of ECDSA over P-256 and P-384 is RFC 6979's, and with its random bytes that of
    /// draft-irtf-cfrg-det-sigs-with-noise (choice 3338). No program reaches it without the
    /// random bytes `sign` draws, so a file of tests is added to `std.crypto` here: the RFC's
    /// vectors (appendices A.2.5 and A.2.6), a hash that is not below the order of the curve, and
    /// fixed bytes in place of the random ones, whose signature was worked out apart from SG.
    #[test]
    fn the_nonce_of_ecdsa_is_that_of_rfc_6979() {
        let probe = "List<byte> signed(read string message, read string hash, read string noise) {
    var secret = Hex.decode(\"c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721\") ?? List<byte>()
    var digest = byte[32]
    if message == \"\" {
        var bytes = Hex.decode(hash) ?? List<byte>()
        digest.copyFrom(bytes)
    } else {
        digest = Sha256.of(message.asBytes())
    }
    var random = Hex.decode(noise) ?? List<byte>()
    return signP256(secret, digest, random)
}

List<byte> signed384(read string message, read string hash, read string noise) {
    var secret = Hex.decode(\"6b9d3dad2e1b8c1c05b19875b6659f4de23c3b667bf297ba9aa47740787137d896d5724e4c70a825f872c9ea60d2edf5\") ?? List<byte>()
    var digest = byte[48]
    if message == \"\" {
        var bytes = Hex.decode(hash) ?? List<byte>()
        digest.copyFrom(bytes)
    } else {
        digest = Sha384.of(message.asBytes())
    }
    var random = Hex.decode(noise) ?? List<byte>()
    return signP384(secret, digest, random)
}

test \"the vectors of RFC 6979\" {
    assert(Hex.encode(signed(\"sample\", \"\", \"\")) == \"3046022100efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716022100f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8\")
    assert(Hex.encode(signed(\"test\", \"\", \"\")) == \"3045022100f1abb023518351cd71d881567b1ea663ed3efcf6c5132b354f28d3b0b7d383670220019f4113742a2b14bd25926b49c649155f267e60d3814b4c0cc84250e46f0083\")
}

test \"a hash not below the order\" {
    assert(Hex.encode(signed(\"\", \"ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\", \"\")) == \"304502201f2adbc54b88764c279f689fc9505959fc9e73e80dc20889a4e0be91865de75b0221009d109b65e2fbfc0ae42ba0b2e5f03670cd458cff4882df6783f3d93d607d1755\")
}

test \"random bytes as the draft puts them\" {
    assert(Hex.encode(signed(\"sample\", \"\", \"0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20\")) == \"30460221008f921763c1baa901677fce6df8f6459a7e4d16d80ebd445ef9777c2f1e0517a402210081d38968695b0309dfe50026d2456411d823e07e22e536d67236d5d5d08444dd\")
}

test \"the vectors of RFC 6979 over P-384\" {
    assert(Hex.encode(signed384(\"sample\", \"\", \"\")) == \"306602310094edbb92a5ecb8aad4736e56c691916b3f88140666ce9fa73d64c4ea95ad133c81a648152e44acf96e36dd1e80fabe4602310099ef4aeb15f178cea1fe40db2603138f130e740a19624526203b6351d0a3a94fa329c145786e679e7b82c71a38628ac8\")
    assert(Hex.encode(signed384(\"test\", \"\", \"\")) == \"30660231008203b63d3c853e8d77227fb377bcf7b7b772e97892a80f36ab775d509d7a5feb0542a7f0812998da8f1dd3ca3cf023db023100ddd0760448d42d8a43af45af836fce4de8be06b485e9b61b827c2f13173923e06a739f040649a667bf3b828246baa5a5\")
}

test \"a hash not below the order of P-384\" {
    assert(Hex.encode(signed384(\"\", \"ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\", \"\")) == \"3066023100d80ff7df60149e5cedb63fac36c3f0c16c47fbf93d40090804dbbaa45249ba8c11475f1b5844cdad9e2dd9528077dab8023100d3e3b8ed8c6bef24339475f39c4223a498647c34f90a5ef26f6f6739bd81a8f9b9acf711f6c2a887a18c64ca2bda854e\")
}

test \"random bytes as the draft puts them, over P-384\" {
    assert(Hex.encode(signed384(\"sample\", \"\", \"0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f30\")) == \"306502305ba4031e9f055551e5a3857b61f2d425f9a0d5356ef2c5fdc01c0d77a0e2daed5a96988dd6ee3c94187e59c7c4a16b86023100b756a0b1e1b1c6c38818fafb24b1f276b55cb0ac8ca9379a08bcbc00389dbcdf075f2340889a176dc5c96df01b2e7e98\")
}
";
        let mut sources = Sources::single("void main() {\n    _ = PrivateKey.ed25519(byte[32])\n    _ = Hex.encode(byte[1])\n}\n", "probe.sg");
        let crypto = STD_MODULES.iter().find(|inner| inner.name == "crypto").expect("std has crypto");
        sources.add("<built-in>/std/crypto/probe.sg".to_string(), crypto.module, probe, true, std_module_map(crypto));
        let mut out = Vec::new();
        let passed = match crate::test_sources(&sources, &mut out) {
            Ok(passed) => passed,
            Err(crate::Stop::Errors(found)) => panic!("{}", found.render_in(&sources)),
            Err(_) => panic!("the tests stop"),
        };
        let said = String::from_utf8(out).expect("text");
        assert!(passed, "{said}");
        assert_eq!(said.lines().filter(|line| line.starts_with("ok    std.crypto: ")).count(), 6, "{said}");
    }

    /// The ciphers of `std.internal` seal and open a text where it is, as `std.tls` has its records
    /// (choice 4425), and no program names them: `tests/probes/aead.sg` is added to the module and its
    /// tests run.
    #[test]
    fn a_message_is_sealed_and_opened_where_it_is() {
        let probe = include_str!("../tests/probes/aead.sg");
        let mut sources = Sources::single("void main() {\n    _ = Aes128Gcm(byte[16])\n    _ = ChaCha20Poly1305(byte[32])\n    _ = Sha256.of(byte[1])\n}\n", "probe.sg");
        let internal = STD_MODULES.iter().find(|inner| inner.name == "internal").expect("std has internal");
        sources.add("<built-in>/std/internal/probe.sg".to_string(), internal.module, probe, true, std_module_map(internal));
        let mut out = Vec::new();
        let passed = match crate::test_sources(&sources, &mut out) {
            Ok(passed) => passed,
            Err(crate::Stop::Errors(found)) => panic!("{}", found.render_in(&sources)),
            Err(_) => panic!("the tests stop"),
        };
        let said = String::from_utf8(out).expect("text");
        assert!(passed, "{said}");
        assert_eq!(said.lines().filter(|line| line.starts_with("ok    std.internal: ")).count(), 3, "{said}");
    }

    /// The frames of HTTP/2 and HPACK are `std.http`'s own, which no program names (choice 3509):
    /// `tests/probes/http2.sg` is added to the module and its tests run, the vectors of RFC 7541
    /// appendix C among them.
    #[test]
    fn the_frames_of_http2_and_hpack_pass_their_tests() {
        let probe = include_str!("../tests/probes/http2.sg");
        let mut sources = Sources::single("void main() {\n    _ = HttpServerOptions {}\n    _ = Hex.encode(byte[1])\n}\n", "probe.sg");
        let http = STD_MODULES.iter().find(|inner| inner.name == "http").expect("std has http");
        sources.add("<built-in>/std/http/probe.sg".to_string(), http.module, probe, true, std_module_map(http));
        let mut out = Vec::new();
        let passed = match crate::test_sources(&sources, &mut out) {
            Ok(passed) => passed,
            Err(crate::Stop::Errors(found)) => panic!("{}", found.render_in(&sources)),
            Err(_) => panic!("the tests stop"),
        };
        let said = String::from_utf8(out).expect("text");
        assert!(passed, "{said}");
        let count = probe.lines().filter(|line| line.starts_with("test \"")).count();
        assert_eq!(said.lines().filter(|line| line.starts_with("ok    std.http: ")).count(), count, "{said}");
    }

    /// The names `build.rs` keeps for the language's own module (choice 2636) are those its files
    /// declare at the top that start with a capital, as the parser reads them.
    #[test]
    fn std_names_are_those_declared() {
        let mut declared = std::collections::BTreeSet::new();
        let modules = STD_MODULES.iter().flat_map(|inner| inner.files.iter());
        for (file, text, _) in STD_FILES.iter().chain(modules) {
            let program = crate::parser::parse(text).unwrap_or_else(|_| panic!("{file} is read"));
            let names = program.structs.iter().map(|decl| &decl.name)
                .chain(program.enums.iter().map(|decl| &decl.name))
                .chain(program.interfaces.iter().map(|decl| &decl.name))
                .chain(program.aliases.iter().map(|decl| &decl.name))
                .chain(program.consts.iter().map(|decl| &decl.name))
                .chain(program.statics.iter().map(|decl| &decl.name))
                // A function of C declared in an `extern` block (`WSAStartup`) has C's name, not one of SG.
                .chain(program.funcs.iter().filter(|func| func.foreign.is_none()).map(|func| &func.name).filter(|name| !name.contains('.')));
            // What the parser makes of its own (`LogFrom#init`) has a `#`, which no name written has.
            declared.extend(names.filter(|name| name.starts_with(|c: char| c.is_ascii_uppercase()) && !name.contains('#')).cloned());
        }
        let kept: std::collections::BTreeSet<String> = STD_NAMES.iter().map(|name| name.to_string()).collect();
        assert_eq!(kept, declared);
    }

    /// A file of a module of `std` is read when a file names one of the types that bring it. A
    /// word that brings one, which a file outside that module declares as a type, a variant or a
    /// const of its own (`HttpBody.Bytes`), must not bring it where it means that of the file: else
    /// the module is read by every program that reads the file. A file that names the module's types
    /// besides (`JsonError` in the file of the server, which reads JSON) reads the module anyway.
    #[test]
    fn no_word_of_another_file_brings_a_module() {
        let mut found = Vec::new();
        for inner in STD_MODULES {
            let brings: HashSet<&str> = inner.files.iter().flat_map(|(_, _, names)| names.iter().copied()).collect();
            let others = STD_FILES.iter().chain(STD_MODULES.iter().filter(|other| other.name != inner.name).flat_map(|other| other.files.iter()));
            for (file, text, _) in others {
                let program = crate::parser::parse(text).unwrap_or_else(|_| panic!("{file} is read"));
                let own: HashSet<&String> = program.structs.iter().map(|decl| &decl.name)
                    .chain(program.enums.iter().map(|decl| &decl.name))
                    .chain(program.enums.iter().flat_map(|decl| decl.variants.iter().map(|variant| &variant.name)))
                    .chain(program.interfaces.iter().map(|decl| &decl.name))
                    .chain(program.consts.iter().map(|decl| &decl.name))
                    .collect();
                let mut brought = HashSet::new();
                names_brought(text, 0, &mut brought);
                let mut named: Vec<String> = brought.into_iter().filter(|name| brings.contains(name.as_str())).collect();
                named.sort();
                if !named.is_empty() && named.iter().all(|name| own.contains(name)) {
                    found.push(format!("{file} brings {} by its own {}", inner.module, named.join(", ")));
                }
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    /// What the loader takes for a use of a name, and what for a variant or a type of the file's
    /// own, which brings nothing.
    #[test]
    fn a_variant_or_a_type_of_the_files_own_brings_nothing() {
        let brought = |text: &str| {
            let mut named = HashSet::new();
            names_brought(text, 0, &mut named);
            let mut named: Vec<String> = named.into_iter().filter(|name| name.starts_with(|c: char| c.is_ascii_uppercase())).collect();
            named.sort();
            named.join(" ")
        };
        // Declared, after the name of the union, and in patterns.
        let union = "union Body {\n    Empty\n    Bytes(List<byte> bytes)\n    Path, Next\n    Code = 4\n}\n\nint size(Body body) {\n    if body is Bytes(_) {\n        return 1\n    }\n    var b = Body.Bytes(List<byte>())\n    return match body {\n        Bytes(bytes) => bytes.length()\n        Ok(Path(p)) => 2\n        Next or Code => 3\n        Empty => 0\n    }\n}\n";
        assert_eq!(brought(union), "List");
        // A type of the file's own means it throughout the file.
        assert_eq!(brought("struct Secret {\n    int n\n}\n\nSecret make() {\n    return Secret { n = 1 }\n}\n"), "");
        // The language's type of that name, written with its module in front, is a use.
        assert_eq!(brought("struct Random {\n    int seed\n}\n\nvoid main() {\n    var r = Random { seed = 7 }\n    var dice = std.Random.fromSeed(1)\n}\n"), "Random");
        // Where a type stands, the word is a use: a variable, a call, a static method, a literal,
        // an argument of a type, a type tested with `is`, a method of a union that gives one.
        assert_eq!(brought("union Way {\n    Path\n    public Bytes bytes(read this) {\n        return Bytes.of(List<byte>())\n    }\n}\n"), "Bytes List");
        assert_eq!(brought("void f(Path p) {\n}\n"), "Path");
        assert_eq!(brought("var j = Json.parse(text)\nvar d = Duration { ms = 1 }\nvar l = List<Bytes>()\nvar s = HttpServer(app)\n"), "Bytes Duration HttpServer Json List");
        assert_eq!(brought("bool f(Thing t) {\n    return t is Handler run\n}\n"), "Handler Thing");
        assert_eq!(brought("var x = std.json.Json.parse(\"1\")\n"), "Json");
        assert_eq!(brought("print($\"{Path.fileName(p)}\")\n"), "Path");
        // The names of methods and functions are kept, whatever stands before them.
        let mut named = HashSet::new();
        names_brought("var text = File.readText(path)\nvar n = Kind.Big.size()\nmatch k {\n    x => count(x)\n}\n", 0, &mut named);
        for kept in ["readText", "size", "count", "x"] {
            assert!(named.contains(kept), "{kept}");
        }
    }

    /// A file of the language's own module reaches its own module alone (choice 2604).
    #[test]
    fn std_reaches_its_own_module_alone() {
        let map = std_map();
        assert!(map.reaches(STD_MODULE));
        assert!(!map.reaches("Entropy"));
        assert!(!map.reaches(""));
        assert!(ModuleMap::default().reaches("Entropy"));
    }
}
