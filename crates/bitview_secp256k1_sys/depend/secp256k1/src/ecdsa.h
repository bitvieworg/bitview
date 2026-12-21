/***********************************************************************
 * Copyright (c) 2013, 2014 Pieter Wuille                              *
 * Distributed under the MIT software license, see the accompanying    *
 * file COPYING or https://www.opensource.org/licenses/mit-license.php.*
 ***********************************************************************/

#ifndef SECP256K1_ECDSA_H
#define SECP256K1_ECDSA_H

#include <stddef.h>

#include "scalar.h"
#include "group.h"
#include "ecmult.h"

static int brksecp256k1_ecdsa_sig_parse(brksecp256k1_scalar *r, brksecp256k1_scalar *s, const unsigned char *sig, size_t size);
static int brksecp256k1_ecdsa_sig_serialize(unsigned char *sig, size_t *size, const brksecp256k1_scalar *r, const brksecp256k1_scalar *s);
static int brksecp256k1_ecdsa_sig_verify(const brksecp256k1_scalar* r, const brksecp256k1_scalar* s, const brksecp256k1_ge *pubkey, const brksecp256k1_scalar *message);
static int brksecp256k1_ecdsa_sig_sign(const brksecp256k1_ecmult_gen_context *ctx, brksecp256k1_scalar* r, brksecp256k1_scalar* s, const brksecp256k1_scalar *seckey, const brksecp256k1_scalar *message, const brksecp256k1_scalar *nonce, int *recid);

#endif /* SECP256K1_ECDSA_H */
