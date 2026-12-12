//! The system's check of a server's chain of certificates (choices 3119, 3388 and 3389), for
//! `System.trustAsync` in the interpreter: what `runtime/trust.c` does for compiled code, the same
//! calls with the same arguments. On macOS Security.framework's `SecTrustEvaluateWithError` with
//! the policy of a server of TLS and no name; on Windows `CertGetCertificateChain` and
//! `CertVerifyCertificateChainPolicy` with the policy of SSL, revocation checked and an answer the
//! system could not get passed over. The name is SG's to check. Each library is taken by name the
//! first time, so the interpreter links neither.

/// What the check said, as `std.tls` reads it: taken, or the kind of `CertificateError`.
pub const TAKEN: i32 = 0;
pub const EXPIRED: i32 = 1;
pub const NOT_YET_VALID: i32 = 2;
pub const NO_PATH: i32 = 3;
pub const NOT_FOR_SERVERS: i32 = 4;
pub const CONSTRAINT: i32 = 5;
pub const BAD_SIGNATURE: i32 = 6;
pub const ALGORITHM: i32 = 7;
pub const REVOKED: i32 = 8;
pub const CRITICAL: i32 = 9;
pub const OTHER: i32 = 10;

/// The most certificates a chain given to the system holds: the client takes 10.
const MOST: usize = 16;

/// The check of `chain`, the DER of each certificate, the server's first: what it said, and the
/// system's words when it refused.
pub fn check(chain: &[Vec<u8>]) -> (i32, String) {
    if chain.is_empty() || chain.len() > MOST {
        return (OTHER, format!("a chain of {} certificates", chain.len()));
    }
    system::check(chain)
}

#[cfg(target_os = "macos")]
mod system {
    use super::*;
    use std::ffi::{c_char, c_int, c_long, c_void, CStr};
    use std::sync::OnceLock;

    extern "C" {
        fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    type DataCreate = unsafe extern "C" fn(*const c_void, *const u8, c_long) -> *const c_void;
    type ArrayCreate = unsafe extern "C" fn(*const c_void, *const *const c_void, c_long, *const c_void) -> *const c_void;
    type Release = unsafe extern "C" fn(*const c_void);
    type ErrorCode = unsafe extern "C" fn(*const c_void) -> c_long;
    type Describe = unsafe extern "C" fn(*const c_void) -> *const c_void;
    type Text = unsafe extern "C" fn(*const c_void, *mut c_char, c_long, u32) -> u8;
    type Certificate = unsafe extern "C" fn(*const c_void, *const c_void) -> *const c_void;
    type Policy = unsafe extern "C" fn(u8, *const c_void) -> *const c_void;
    type Trust = unsafe extern "C" fn(*const c_void, *const c_void, *mut *const c_void) -> i32;
    type Evaluate = unsafe extern "C" fn(*const c_void, *mut *const c_void) -> bool;

    struct Functions {
        data: DataCreate,
        array: ArrayCreate,
        release: Release,
        code: ErrorCode,
        describe: Describe,
        text: Text,
        callbacks: *const c_void,
        certificate: Certificate,
        policy: Policy,
        trust: Trust,
        evaluate: Evaluate,
    }

    // SAFETY: addresses of functions and of a constant of the system, the same on every thread.
    unsafe impl Send for Functions {}
    unsafe impl Sync for Functions {}

    fn functions() -> Option<&'static Functions> {
        static FUNCTIONS: OnceLock<Option<Functions>> = OnceLock::new();
        FUNCTIONS
            .get_or_init(|| {
                const NOW: c_int = 2;
                // SAFETY: libraries of the system, opened once and never closed; each address is
                // that of the function the type says (the headers of Security and CoreFoundation).
                unsafe {
                    let security = dlopen(c"/System/Library/Frameworks/Security.framework/Security".as_ptr(), NOW);
                    let foundation = dlopen(c"/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation".as_ptr(), NOW);
                    if security.is_null() || foundation.is_null() {
                        return None;
                    }
                    let find = |handle: *mut c_void, name: &CStr| {
                        let found = dlsym(handle, name.as_ptr());
                        (!found.is_null()).then_some(found)
                    };
                    Some(Functions {
                        data: std::mem::transmute::<*mut c_void, DataCreate>(find(foundation, c"CFDataCreate")?),
                        array: std::mem::transmute::<*mut c_void, ArrayCreate>(find(foundation, c"CFArrayCreate")?),
                        release: std::mem::transmute::<*mut c_void, Release>(find(foundation, c"CFRelease")?),
                        code: std::mem::transmute::<*mut c_void, ErrorCode>(find(foundation, c"CFErrorGetCode")?),
                        describe: std::mem::transmute::<*mut c_void, Describe>(find(foundation, c"CFErrorCopyDescription")?),
                        text: std::mem::transmute::<*mut c_void, Text>(find(foundation, c"CFStringGetCString")?),
                        callbacks: find(foundation, c"kCFTypeArrayCallBacks")?,
                        certificate: std::mem::transmute::<*mut c_void, Certificate>(find(security, c"SecCertificateCreateWithData")?),
                        policy: std::mem::transmute::<*mut c_void, Policy>(find(security, c"SecPolicyCreateSSL")?),
                        trust: std::mem::transmute::<*mut c_void, Trust>(find(security, c"SecTrustCreateWithCertificates")?),
                        evaluate: std::mem::transmute::<*mut c_void, Evaluate>(find(security, c"SecTrustEvaluateWithError")?),
                    })
                }
            })
            .as_ref()
    }

    /// The codes of SecBase.h, each as `std.tls` names it; any other is told in the system's words.
    fn kind(code: c_long) -> i32 {
        match code {
            -67818 => EXPIRED,
            -67819 => NOT_YET_VALID,
            -67843 | -25318 => NO_PATH,
            -67820 => REVOKED,
            -67609 | -67608 => NOT_FOR_SERVERS,
            -67611 | -67900 => CONSTRAINT,
            -67688 => BAD_SIGNATURE,
            -67735 => ALGORITHM,
            -67603 => CRITICAL,
            _ => OTHER,
        }
    }

    pub fn check(chain: &[Vec<u8>]) -> (i32, String) {
        let Some(f) = functions() else {
            return (OTHER, "Security.framework could not be loaded".to_string());
        };
        // SAFETY: each object is made by the function of CoreFoundation or Security that makes it,
        // given what its header asks, and released once; the bytes outlive the calls.
        unsafe {
            let mut certificates = Vec::new();
            for der in chain {
                let data = (f.data)(std::ptr::null(), der.as_ptr(), der.len() as c_long);
                let certificate = if data.is_null() { std::ptr::null() } else { (f.certificate)(std::ptr::null(), data) };
                if !data.is_null() {
                    (f.release)(data);
                }
                if certificate.is_null() {
                    break;
                }
                certificates.push(certificate);
            }
            let said = if certificates.len() < chain.len() {
                (OTHER, format!("the system cannot read certificate {} of the chain", certificates.len() + 1))
            } else {
                let array = (f.array)(std::ptr::null(), certificates.as_ptr(), certificates.len() as c_long, f.callbacks);
                let policy = (f.policy)(1, std::ptr::null());
                let mut trust = std::ptr::null();
                let status = if array.is_null() || policy.is_null() { -1 } else { (f.trust)(array, policy, &mut trust) };
                if !array.is_null() {
                    (f.release)(array);
                }
                if !policy.is_null() {
                    (f.release)(policy);
                }
                if status != 0 || trust.is_null() {
                    (OTHER, format!("SecTrustCreateWithCertificates gave {status}"))
                } else {
                    let mut error = std::ptr::null();
                    let said = if (f.evaluate)(trust, &mut error) {
                        (TAKEN, String::new())
                    } else if error.is_null() {
                        (OTHER, "SecTrustEvaluateWithError refused it and said nothing".to_string())
                    } else {
                        let code = (f.code)(error);
                        let text = (f.describe)(error);
                        let mut words = [0 as c_char; 512];
                        // kCFStringEncodingUTF8
                        let message = if !text.is_null() && (f.text)(text, words.as_mut_ptr(), words.len() as c_long, 0x0800_0100) != 0 {
                            CStr::from_ptr(words.as_ptr()).to_string_lossy().into_owned()
                        } else {
                            format!("error {code}")
                        };
                        if !text.is_null() {
                            (f.release)(text);
                        }
                        (kind(code), message)
                    };
                    if !error.is_null() {
                        (f.release)(error);
                    }
                    (f.release)(trust);
                    said
                }
            };
            for certificate in certificates {
                (f.release)(certificate);
            }
            said
        }
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::ffi::{c_char, c_void, CStr};
    use std::sync::OnceLock;

    type Handle = *mut c_void;

    extern "system" {
        fn LoadLibraryExW(name: *const u16, file: Handle, flags: u32) -> Handle;
        fn GetProcAddress(module: Handle, name: *const c_char) -> *mut c_void;
        fn GetLastError() -> u32;
        fn FormatMessageW(flags: u32, source: *const c_void, code: u32, language: u32, buffer: *mut u16, size: u32, args: *const c_void) -> u32;
    }

    // CERT_CHAIN_PARA, with its CERT_USAGE_MATCH and CERT_ENHKEY_USAGE kept as the structs they are:
    // each holds a pointer, so each starts on 8 bytes.
    #[repr(C)]
    struct EnhancedKeyUsage {
        count: u32,
        usages: *const *const c_char,
    }
    #[repr(C)]
    struct UsageMatch {
        kind: u32,
        usage: EnhancedKeyUsage,
    }
    #[repr(C)]
    struct ChainPara {
        size: u32,
        usage: UsageMatch,
    }
    #[repr(C)]
    struct SslPara {
        size: u32,
        auth_type: u32,
        checks: u32,
        server_name: *const u16,
    }
    #[repr(C)]
    struct PolicyPara {
        size: u32,
        flags: u32,
        extra: *const SslPara,
    }
    #[repr(C)]
    struct PolicyStatus {
        size: u32,
        error: u32,
        chain_index: i32,
        element_index: i32,
        extra: *mut c_void,
    }

    type Make = unsafe extern "system" fn(u32, *const u8, u32) -> *const c_void;
    type Open = unsafe extern "system" fn(*const c_char, u32, usize, u32, *const c_void) -> Handle;
    type Add = unsafe extern "system" fn(Handle, u32, *const u8, u32, u32, *mut *const c_void) -> i32;
    type Get = unsafe extern "system" fn(Handle, *const c_void, *const c_void, Handle, *const ChainPara, u32, *const c_void, *mut *const c_void) -> i32;
    type Verify = unsafe extern "system" fn(*const c_char, *const c_void, *const PolicyPara, *mut PolicyStatus) -> i32;
    type FreeChain = unsafe extern "system" fn(*const c_void);
    type FreeCertificate = unsafe extern "system" fn(*const c_void) -> i32;
    type Close = unsafe extern "system" fn(Handle, u32) -> i32;

    struct Functions {
        make: Make,
        open: Open,
        add: Add,
        get: Get,
        verify: Verify,
        free_chain: FreeChain,
        free_certificate: FreeCertificate,
        close: Close,
    }

    fn functions() -> Option<&'static Functions> {
        static FUNCTIONS: OnceLock<Option<Functions>> = OnceLock::new();
        FUNCTIONS
            .get_or_init(|| {
                const SEARCH_SYSTEM32: u32 = 0x800;
                let name: Vec<u16> = "crypt32.dll\0".encode_utf16().collect();
                // SAFETY: a library of the system, loaded once and never let go of; each address is
                // that of the function the type says (wincrypt.h).
                unsafe {
                    let crypt = LoadLibraryExW(name.as_ptr(), std::ptr::null_mut(), SEARCH_SYSTEM32);
                    if crypt.is_null() {
                        return None;
                    }
                    let find = |name: &CStr| {
                        let found = GetProcAddress(crypt, name.as_ptr());
                        (!found.is_null()).then_some(found)
                    };
                    Some(Functions {
                        make: std::mem::transmute::<*mut c_void, Make>(find(c"CertCreateCertificateContext")?),
                        open: std::mem::transmute::<*mut c_void, Open>(find(c"CertOpenStore")?),
                        add: std::mem::transmute::<*mut c_void, Add>(find(c"CertAddEncodedCertificateToStore")?),
                        get: std::mem::transmute::<*mut c_void, Get>(find(c"CertGetCertificateChain")?),
                        verify: std::mem::transmute::<*mut c_void, Verify>(find(c"CertVerifyCertificateChainPolicy")?),
                        free_chain: std::mem::transmute::<*mut c_void, FreeChain>(find(c"CertFreeCertificateChain")?),
                        free_certificate: std::mem::transmute::<*mut c_void, FreeCertificate>(find(c"CertFreeCertificateContext")?),
                        close: std::mem::transmute::<*mut c_void, Close>(find(c"CertCloseStore")?),
                    })
                }
            })
            .as_ref()
    }

    /// The codes of winerror.h, each as `std.tls` names it; any other is told in the system's words.
    fn kind(code: u32) -> i32 {
        match code {
            0x800B_0101 => EXPIRED,
            0x800B_0109 | 0x800B_010A | 0x800B_0112 => NO_PATH,
            0x800B_010C | 0x8009_2010 => REVOKED,
            0x800B_0110 | 0x800B_0106 => NOT_FOR_SERVERS,
            0x800B_0103 | 0x800B_0104 | 0x800B_0114 => CONSTRAINT,
            0x8009_6004 => BAD_SIGNATURE,
            0x800B_0105 => CRITICAL,
            _ => OTHER,
        }
    }

    /// The system's words for `code`, its line break and full stop taken off.
    fn words(code: u32) -> String {
        const FROM_SYSTEM: u32 = 0x1000;
        const IGNORE_INSERTS: u32 = 0x200;
        let mut wide = [0u16; 512];
        // SAFETY: the buffer is as long as the size given.
        let got = unsafe { FormatMessageW(FROM_SYSTEM | IGNORE_INSERTS, std::ptr::null(), code, 0, wide.as_mut_ptr(), wide.len() as u32, std::ptr::null()) };
        let text = String::from_utf16_lossy(&wide[..got as usize]);
        let text = text.trim_end_matches(['\r', '\n', ' ', '.']);
        match text.is_empty() {
            true => format!("error 0x{code:08X}"),
            false => text.to_string(),
        }
    }

    pub fn check(chain: &[Vec<u8>]) -> (i32, String) {
        const X509: u32 = 1;
        const MEMORY: usize = 2;
        const ADD_ALWAYS: u32 = 4;
        const AND: u32 = 0;
        const EXCLUDE_ROOT: u32 = 0x4000_0000;
        const SSL: usize = 4;
        const SERVER: u32 = 2;
        const IGNORE_NAME: u32 = 0x1000;
        const IGNORE_REVOCATION_UNKNOWN: u32 = 0xF00;
        let Some(f) = functions() else {
            return (OTHER, "crypt32.dll could not be loaded".to_string());
        };
        // SAFETY: each object is made by the function of crypt32 that makes it, given what
        // wincrypt.h asks, and freed once; the bytes and the structs outlive the calls.
        unsafe {
            let leaf = (f.make)(X509, chain[0].as_ptr(), chain[0].len() as u32);
            if leaf.is_null() {
                return (OTHER, "the system cannot read the first certificate of the chain".to_string());
            }
            // The certificates the server sent with it, which the system may build the path through.
            let sent = (f.open)(MEMORY as *const c_char, 0, 0, 0, std::ptr::null());
            if !sent.is_null() {
                for der in &chain[1..] {
                    (f.add)(sent, X509, der.as_ptr(), der.len() as u32, ADD_ALWAYS, std::ptr::null_mut());
                }
            }
            let server_auth = c"1.3.6.1.5.5.7.3.1";
            let usages = [server_auth.as_ptr()];
            let para = ChainPara {
                size: std::mem::size_of::<ChainPara>() as u32,
                usage: UsageMatch { kind: AND, usage: EnhancedKeyUsage { count: 1, usages: usages.as_ptr() } },
            };
            let mut built = std::ptr::null();
            let said = if (f.get)(std::ptr::null_mut(), leaf, std::ptr::null(), sent, &para, EXCLUDE_ROOT, std::ptr::null(), &mut built) == 0 {
                (OTHER, words(GetLastError()))
            } else {
                // No name is given: SG checks it.
                let ssl = SslPara { size: std::mem::size_of::<SslPara>() as u32, auth_type: SERVER, checks: IGNORE_NAME, server_name: std::ptr::null() };
                let policy = PolicyPara { size: std::mem::size_of::<PolicyPara>() as u32, flags: IGNORE_REVOCATION_UNKNOWN, extra: &ssl };
                let mut status = PolicyStatus { size: std::mem::size_of::<PolicyStatus>() as u32, error: 0, chain_index: 0, element_index: 0, extra: std::ptr::null_mut() };
                let said = if (f.verify)(SSL as *const c_char, built, &policy, &mut status) == 0 {
                    (OTHER, words(GetLastError()))
                } else if status.error == 0 {
                    (TAKEN, String::new())
                } else {
                    (kind(status.error), words(status.error))
                };
                (f.free_chain)(built);
                said
            };
            if !sent.is_null() {
                (f.close)(sent, 0);
            }
            (f.free_certificate)(leaf);
            said
        }
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod system {
    use super::*;

    pub fn check(_chain: &[Vec<u8>]) -> (i32, String) {
        (OTHER, "this system has no check of its own".to_string())
    }
}
