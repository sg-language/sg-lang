#include "Hacl_Curve25519_51.c"
#include "Hacl_Hash_SHA2.c"
#include "Hacl_Ed25519.c"

/* HACL* reads a message from its address and counts from it, also where it has no bytes, and C
   gives neither `memcpy` nor an addition a NULL, even for no bytes: glibc says so of `memcpy`, and
   the sanitizers stop a program that does it. A place of SG that holds nothing may have no address
   (NULL), so an empty message is given the address of a byte of the call's own, which nothing
   reads, since no byte of it is hashed. */
void sg_ed25519_sign(uint8_t *signature, uint8_t *expanded, uint32_t message_length, uint8_t *message) {
    uint8_t none[1] = { 0 };
    Hacl_Ed25519_sign_expanded(signature, expanded, message_length, message != NULL ? message : none);
}

bool sg_ed25519_verify(uint8_t *public_key, uint32_t message_length, uint8_t *message, uint8_t *signature) {
    uint8_t none[1] = { 0 };
    return Hacl_Ed25519_verify(public_key, message_length, message != NULL ? message : none, signature);
}
