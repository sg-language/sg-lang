#include "Hacl_Bignum.c"
#include "Hacl_Bignum64.c"

/* What HACL*'s arithmetic of Montgomery needs of an odd modulus `n` of `len` words, found once,
   when a key of RSA is read, and kept with it: `r2`, 2^(128 len) mod n in `len` words, and `mu`,
   -1/n mod 2^64. HACL*'s functions without `_precomp` find both again at each call, which for a
   modulus of 2,048 bits is most of the time of a check of a signature. The count of doublings
   that makes `r2` depends on the place of the top word of `n` alone, as in HACL*'s own. */
void sg_rsa_prepare(uint32_t len, uint64_t *n, uint64_t *r2, uint64_t *mu) {
    uint32_t bits = 64U * (uint32_t)Hacl_Bignum_Lib_bn_get_top_index_u64(len, n);
    Hacl_Bignum_Montgomery_bn_precomp_r2_mod_n_u64(len, bits, n, r2);
    *mu = Hacl_Bignum_ModInvLimb_mod_inv_uint64(n[0U]);
}

/* HACL*'s functions with `_precomp`, given the context they read from the words SG keeps, made
   on the stack. */
void sg_rsa_reduce(uint32_t len, uint64_t *n, uint64_t *r2, uint64_t mu, uint64_t *a, uint64_t *out) {
    Hacl_Bignum_MontArithmetic_bn_mont_ctx_u64 context = { len, n, mu, r2 };
    Hacl_Bignum64_mod_precomp(&context, a, out);
}

void sg_rsa_power(uint32_t len, uint64_t *n, uint64_t *r2, uint64_t mu, uint64_t *a, uint32_t bits, uint64_t *exponent, uint64_t *out) {
    Hacl_Bignum_MontArithmetic_bn_mont_ctx_u64 context = { len, n, mu, r2 };
    Hacl_Bignum64_mod_exp_consttime_precomp(&context, a, bits, exponent, out);
}

void sg_rsa_power_public(uint32_t len, uint64_t *n, uint64_t *r2, uint64_t mu, uint64_t *a, uint32_t bits, uint64_t *exponent, uint64_t *out) {
    Hacl_Bignum_MontArithmetic_bn_mont_ctx_u64 context = { len, n, mu, r2 };
    Hacl_Bignum64_mod_exp_vartime_precomp(&context, a, bits, exponent, out);
}
