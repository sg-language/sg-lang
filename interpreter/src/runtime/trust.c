/* The system's check of a server's chain of certificates (choices 3119, 3388 and 3389), for
   `System.trustAsync`: on macOS Security.framework's `SecTrustEvaluateWithError` with the policy
   of a server of TLS and no name, on Windows `CertGetCertificateChain` and
   `CertVerifyCertificateChainPolicy` with the policy of SSL, revocation checked and an answer the
   system could not get passed over. The name is SG's to check, on every system. Both libraries are
   taken by name the first time, so a program links neither (as watch.c takes FSEvents). The check
   may wait for the network (an intermediate the server did not send, revocation), so it runs on a
   thread of input and output while the task waits. */

/* What the check said, as `std.tls` reads it: taken, or the kind of `CertificateError`. */
enum {
    SG_TRUST_TAKEN = 0,
    SG_TRUST_EXPIRED = 1,
    SG_TRUST_NOT_YET_VALID = 2,
    SG_TRUST_NO_PATH = 3,
    SG_TRUST_NOT_FOR_SERVERS = 4,
    SG_TRUST_CONSTRAINT = 5,
    SG_TRUST_BAD_SIGNATURE = 6,
    SG_TRUST_ALGORITHM = 7,
    SG_TRUST_REVOKED = 8,
    SG_TRUST_CRITICAL = 9,
    SG_TRUST_OTHER = 10
};
/* The most certificates a chain given to the system holds: the client takes 10. */
#define SG_TRUST_MOST 16

#if defined(__APPLE__)
#include <dlfcn.h>
static struct {
    const void* (*data)(const void*, const uint8_t*, long);
    const void* (*array)(const void*, const void**, long, const void*);
    void (*release)(const void*);
    long (*code)(const void*);
    const void* (*describe)(const void*);
    uint8_t (*text)(const void*, char*, long, uint32_t);
    const void* callbacks;
    const void* (*certificate)(const void*, const void*);
    const void* (*policy)(uint8_t, const void*);
    int32_t (*trust)(const void*, const void*, const void**);
    bool (*evaluate)(const void*, const void**);
    bool loaded;
} sg_sec;
static pthread_once_t sg_sec_once = PTHREAD_ONCE_INIT;
static void sg_sec_load(void) {
    void* security = dlopen("/System/Library/Frameworks/Security.framework/Security", RTLD_NOW);
    void* foundation = dlopen("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation", RTLD_NOW);
    if (!security || !foundation) return;
#define SG_SEC_FIND(field, handle, name) if (!(*(void**)&sg_sec.field = dlsym(handle, name))) return
    SG_SEC_FIND(data, foundation, "CFDataCreate");
    SG_SEC_FIND(array, foundation, "CFArrayCreate");
    SG_SEC_FIND(release, foundation, "CFRelease");
    SG_SEC_FIND(code, foundation, "CFErrorGetCode");
    SG_SEC_FIND(describe, foundation, "CFErrorCopyDescription");
    SG_SEC_FIND(text, foundation, "CFStringGetCString");
    SG_SEC_FIND(callbacks, foundation, "kCFTypeArrayCallBacks");
    SG_SEC_FIND(certificate, security, "SecCertificateCreateWithData");
    SG_SEC_FIND(policy, security, "SecPolicyCreateSSL");
    SG_SEC_FIND(trust, security, "SecTrustCreateWithCertificates");
    SG_SEC_FIND(evaluate, security, "SecTrustEvaluateWithError");
#undef SG_SEC_FIND
    sg_sec.loaded = true;
}
/* The codes of SecBase.h, each as `std.tls` names it; any other is told in the system's words. */
static int sg_trust_kind(long code) {
    switch (code) {
    case -67818: return SG_TRUST_EXPIRED;            /* errSecCertificateExpired */
    case -67819: return SG_TRUST_NOT_YET_VALID;      /* errSecCertificateNotValidYet */
    case -67843:                                     /* errSecNotTrusted */
    case -25318: return SG_TRUST_NO_PATH;            /* errSecCreateChainFailed */
    case -67820: return SG_TRUST_REVOKED;            /* errSecCertificateRevoked */
    case -67609:                                     /* errSecInvalidExtendedKeyUsage */
    case -67608: return SG_TRUST_NOT_FOR_SERVERS;    /* errSecInvalidKeyUsageForPolicy */
    case -67611:                                     /* errSecPathLengthConstraintExceeded */
    case -67900: return SG_TRUST_CONSTRAINT;         /* errSecCertificateNameNotAllowed */
    case -67688: return SG_TRUST_BAD_SIGNATURE;      /* errSecInvalidSignature */
    case -67735: return SG_TRUST_ALGORITHM;          /* errSecUnsupportedKeySize */
    case -67603: return SG_TRUST_CRITICAL;           /* errSecUnknownCriticalExtensionFlag */
    default: return SG_TRUST_OTHER;
    }
}
static int sg_trust_check(const uint8_t* der, const int64_t* lens, int64_t n, char* message, size_t room) {
    pthread_once(&sg_sec_once, sg_sec_load);
    if (!sg_sec.loaded) {
        snprintf(message, room, "Security.framework could not be loaded");
        return SG_TRUST_OTHER;
    }
    const void* certificates[SG_TRUST_MOST];
    int64_t made = 0;
    for (int64_t i = 0, at = 0; i < n; at += lens[i], i++) {
        const void* data = sg_sec.data(NULL, der + at, (long)lens[i]);
        const void* certificate = data ? sg_sec.certificate(NULL, data) : NULL;
        if (data) sg_sec.release(data);
        if (!certificate) break;
        certificates[made++] = certificate;
    }
    int kind = SG_TRUST_OTHER;
    if (made < n) {
        snprintf(message, room, "the system cannot read certificate %lld of the chain", (long long)made + 1);
    } else {
        const void* chain = sg_sec.array(NULL, certificates, (long)n, sg_sec.callbacks);
        const void* policy = sg_sec.policy(1, NULL);
        const void* trust = NULL;
        int32_t status = chain && policy ? sg_sec.trust(chain, policy, &trust) : -1;
        if (chain) sg_sec.release(chain);
        if (policy) sg_sec.release(policy);
        if (status || !trust) {
            snprintf(message, room, "SecTrustCreateWithCertificates gave %d", (int)status);
        } else {
            const void* error = NULL;
            if (sg_sec.evaluate(trust, &error)) {
                kind = SG_TRUST_TAKEN;
            } else if (!error) {
                snprintf(message, room, "SecTrustEvaluateWithError refused it and said nothing");
            } else {
                kind = sg_trust_kind(sg_sec.code(error));
                const void* text = sg_sec.describe(error);
                /* kCFStringEncodingUTF8 */
                if (!text || !sg_sec.text(text, message, (long)room, 0x08000100)) snprintf(message, room, "error %ld", sg_sec.code(error));
                if (text) sg_sec.release(text);
            }
            if (error) sg_sec.release(error);
            sg_sec.release(trust);
        }
    }
    for (int64_t i = 0; i < made; i++) sg_sec.release(certificates[i]);
    return kind;
}
#elif defined(_WIN32)
#include <wincrypt.h>
#ifndef SECURITY_FLAG_IGNORE_CERT_CN_INVALID
#define SECURITY_FLAG_IGNORE_CERT_CN_INVALID 0x00001000
#endif
typedef PCCERT_CONTEXT(WINAPI* sg_cert_make)(DWORD, const BYTE*, DWORD);
typedef HCERTSTORE(WINAPI* sg_store_open)(LPCSTR, DWORD, HCRYPTPROV_LEGACY, DWORD, const void*);
typedef BOOL(WINAPI* sg_store_add)(HCERTSTORE, DWORD, const BYTE*, DWORD, DWORD, PCCERT_CONTEXT*);
typedef BOOL(WINAPI* sg_chain_get)(HCERTCHAINENGINE, PCCERT_CONTEXT, LPFILETIME, HCERTSTORE, PCERT_CHAIN_PARA, DWORD, LPVOID, PCCERT_CHAIN_CONTEXT*);
typedef BOOL(WINAPI* sg_chain_verify)(LPCSTR, PCCERT_CHAIN_CONTEXT, PCERT_CHAIN_POLICY_PARA, PCERT_CHAIN_POLICY_STATUS);
typedef VOID(WINAPI* sg_chain_free)(PCCERT_CHAIN_CONTEXT);
typedef BOOL(WINAPI* sg_cert_free)(PCCERT_CONTEXT);
typedef BOOL(WINAPI* sg_store_close)(HCERTSTORE, DWORD);
static struct {
    sg_cert_make make;
    sg_store_open open;
    sg_store_add add;
    sg_chain_get get;
    sg_chain_verify verify;
    sg_chain_free free_chain;
    sg_cert_free free_cert;
    sg_store_close close;
    bool loaded;
} sg_crypt;
static INIT_ONCE sg_crypt_once = INIT_ONCE_STATIC_INIT;
static BOOL CALLBACK sg_crypt_load(PINIT_ONCE once, PVOID given, PVOID* made) {
    (void)once; (void)given; (void)made;
    HMODULE crypt = LoadLibraryExW(L"crypt32.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!crypt) return TRUE;
#define SG_CRYPT_FIND(field, type, name) if (!(sg_crypt.field = (type)(void*)GetProcAddress(crypt, name))) return TRUE
    SG_CRYPT_FIND(make, sg_cert_make, "CertCreateCertificateContext");
    SG_CRYPT_FIND(open, sg_store_open, "CertOpenStore");
    SG_CRYPT_FIND(add, sg_store_add, "CertAddEncodedCertificateToStore");
    SG_CRYPT_FIND(get, sg_chain_get, "CertGetCertificateChain");
    SG_CRYPT_FIND(verify, sg_chain_verify, "CertVerifyCertificateChainPolicy");
    SG_CRYPT_FIND(free_chain, sg_chain_free, "CertFreeCertificateChain");
    SG_CRYPT_FIND(free_cert, sg_cert_free, "CertFreeCertificateContext");
    SG_CRYPT_FIND(close, sg_store_close, "CertCloseStore");
#undef SG_CRYPT_FIND
    sg_crypt.loaded = true;
    return TRUE;
}
/* The codes of winerror.h, each as `std.tls` names it; any other is told in the system's words. */
static int sg_trust_kind(DWORD code) {
    switch (code) {
    case 0x800B0101: return SG_TRUST_EXPIRED;            /* CERT_E_EXPIRED, either side of its time */
    case 0x800B0109:                                     /* CERT_E_UNTRUSTEDROOT */
    case 0x800B010A:                                     /* CERT_E_CHAINING */
    case 0x800B0112: return SG_TRUST_NO_PATH;            /* CERT_E_UNTRUSTEDCA */
    case 0x800B010C:                                     /* CERT_E_REVOKED */
    case 0x80092010: return SG_TRUST_REVOKED;            /* CRYPT_E_REVOKED */
    case 0x800B0110:                                     /* CERT_E_WRONG_USAGE */
    case 0x800B0106: return SG_TRUST_NOT_FOR_SERVERS;    /* CERT_E_PURPOSE */
    case 0x800B0103:                                     /* CERT_E_ROLE */
    case 0x800B0104:                                     /* CERT_E_PATHLENCONST */
    case 0x800B0114: return SG_TRUST_CONSTRAINT;         /* CERT_E_INVALID_NAME */
    case 0x80096004: return SG_TRUST_BAD_SIGNATURE;      /* TRUST_E_CERT_SIGNATURE */
    case 0x800B0105: return SG_TRUST_CRITICAL;           /* CERT_E_CRITICAL */
    default: return SG_TRUST_OTHER;
    }
}
/* The system's words for `code`, in UTF-8, its line break taken off. */
static void sg_trust_words(DWORD code, char* message, size_t room) {
    wchar_t wide[512];
    DWORD got = FormatMessageW(FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS, NULL, code, 0, wide, 512, NULL);
    while (got > 0 && (wide[got - 1] == L'\n' || wide[got - 1] == L'\r' || wide[got - 1] == L' ' || wide[got - 1] == L'.')) got--;
    int written = got ? WideCharToMultiByte(CP_UTF8, 0, wide, (int)got, message, (int)room - 1, NULL, NULL) : 0;
    if (written > 0) message[written] = 0;
    else snprintf(message, room, "error 0x%08lX", (unsigned long)code);
}
static int sg_trust_check(const uint8_t* der, const int64_t* lens, int64_t n, char* message, size_t room) {
    InitOnceExecuteOnce(&sg_crypt_once, sg_crypt_load, NULL, NULL);
    if (!sg_crypt.loaded) {
        snprintf(message, room, "crypt32.dll could not be loaded");
        return SG_TRUST_OTHER;
    }
    PCCERT_CONTEXT leaf = sg_crypt.make(X509_ASN_ENCODING, der, (DWORD)lens[0]);
    if (!leaf) {
        snprintf(message, room, "the system cannot read the first certificate of the chain");
        return SG_TRUST_OTHER;
    }
    /* The certificates the server sent with it, which the system may build the path through. */
    HCERTSTORE sent = sg_crypt.open((LPCSTR)CERT_STORE_PROV_MEMORY, 0, 0, 0, NULL);
    for (int64_t i = 1, at = lens[0]; sent && i < n; at += lens[i], i++) {
        (void)sg_crypt.add(sent, X509_ASN_ENCODING, der + at, (DWORD)lens[i], CERT_STORE_ADD_ALWAYS, NULL);
    }
    LPSTR server_auth = (LPSTR)szOID_PKIX_KP_SERVER_AUTH;
    CERT_CHAIN_PARA para;
    memset(&para, 0, sizeof para);
    para.cbSize = sizeof para;
    para.RequestedUsage.dwType = USAGE_MATCH_TYPE_AND;
    para.RequestedUsage.Usage.cUsageIdentifier = 1;
    para.RequestedUsage.Usage.rgpszUsageIdentifier = &server_auth;
    PCCERT_CHAIN_CONTEXT chain = NULL;
    int kind = SG_TRUST_OTHER;
    if (!sg_crypt.get(NULL, leaf, NULL, sent, &para, CERT_CHAIN_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT, NULL, &chain)) {
        sg_trust_words(GetLastError(), message, room);
    } else {
        SSL_EXTRA_CERT_CHAIN_POLICY_PARA ssl;
        memset(&ssl, 0, sizeof ssl);
        ssl.cbSize = sizeof ssl;
        ssl.dwAuthType = AUTHTYPE_SERVER;
        /* No name is given: SG checks it. */
        ssl.fdwChecks = SECURITY_FLAG_IGNORE_CERT_CN_INVALID;
        CERT_CHAIN_POLICY_PARA policy;
        memset(&policy, 0, sizeof policy);
        policy.cbSize = sizeof policy;
        policy.dwFlags = CERT_CHAIN_POLICY_IGNORE_ALL_REV_UNKNOWN_FLAGS;
        policy.pvExtraPolicyPara = &ssl;
        CERT_CHAIN_POLICY_STATUS status;
        memset(&status, 0, sizeof status);
        status.cbSize = sizeof status;
        if (!sg_crypt.verify(CERT_CHAIN_POLICY_SSL, chain, &policy, &status)) {
            sg_trust_words(GetLastError(), message, room);
        } else if (status.dwError == 0) {
            kind = SG_TRUST_TAKEN;
        } else {
            kind = sg_trust_kind(status.dwError);
            sg_trust_words(status.dwError, message, room);
        }
        sg_crypt.free_chain(chain);
    }
    if (sent) sg_crypt.close(sent, 0);
    sg_crypt.free_cert(leaf);
    return kind;
}
#else
static int sg_trust_check(const uint8_t* der, const int64_t* lens, int64_t n, char* message, size_t room) {
    (void)der; (void)lens; (void)n;
    snprintf(message, room, "this system has no check of its own");
    return SG_TRUST_OTHER;
}
#endif

/* The check on a thread of input and output: the chain's bytes and their lengths are copied into
   the work, which outlives a task that a cancel lets go of it. */
typedef struct {
    sg_far away;
    int64_t n;
    int kind;
    char message[512];
    int64_t lens[SG_TRUST_MOST];
    uint8_t der[];
} sg_trust_work;
static void sg_trust_run(sg_far* f) {
    sg_trust_work* x = (sg_trust_work*)f;
    x->kind = sg_trust_check(x->der, x->lens, x->n, x->message, sizeof x->message);
}
/* The wait in the frame of the task. `state`: SG_WAITING, SG_OVER (with `kind` and `message`), or
   SG_CANCELLED. */
typedef struct { sg_wait w; int state; int kind; char message[512]; } sg_io_trust;
static void sg_trust_start(sg_io_trust* x, const uint8_t* der, int64_t der_len, const int64_t* lens, int64_t n, sg_cancel* token, const char* loc) {
    x->kind = SG_TRUST_OTHER;
    x->message[0] = 0;
    x->state = SG_OVER;
    memset(&x->w, 0, sizeof x->w);
    if (sg_cancelled(token) || sg_job_cut()) {
        x->state = SG_CANCELLED;
        return;
    }
    if (n < 1 || n > SG_TRUST_MOST) {
        snprintf(x->message, sizeof x->message, "a chain of %lld certificates", (long long)n);
        return;
    }
    sg_trust_work* f = calloc(1, sizeof *f + (size_t)der_len);
    if (!f) abort();
    f->n = n;
    memcpy(f->lens, lens, (size_t)n * sizeof *lens);
    memcpy(f->der, der, (size_t)der_len);
    f->away.run = sg_trust_run;
    f->away.keep = true;
    x->state = sg_far_start(&f->away, &x->w, token, loc);
}
static bool sg_trust_ready(sg_io_trust* x) {
    if (x->state != SG_WAITING) return true;
    if (!sg_wait_settled(&x->w)) return false;
    x->state = sg_wait_state(&x->w);
    if (x->state != SG_CANCELLED) {
        sg_trust_work* f = (sg_trust_work*)x->w.on.away;
        x->kind = f->kind;
        memcpy(x->message, f->message, sizeof x->message);
        free(f);
    }
    return true;
}
