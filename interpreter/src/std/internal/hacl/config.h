/* What HACL*'s `configure` writes for the machine it runs on, written here for every machine a
   program is built for (choice 3331): the proven assembly of AES-GCM is compiled on x86-64. The code
   for vectors is not named here, since EverCrypt's C would call it too: `chacha20poly1305.c` says
   for its own files where they are compiled (choice 4424). `SG_NO_HARDWARE` builds a program that uses none of the
   processor's instructions, for the tests of the code that does without them. */
#ifndef SG_HACL_CONFIG_H
#define SG_HACL_CONFIG_H
#if (defined(__x86_64__) || defined(_M_X64)) && !defined(SG_NO_HARDWARE)
#define HACL_CAN_COMPILE_VALE 1
#endif
#endif
