/***********************************************************************
 * Copyright (c) 2013, 2014 Pieter Wuille                              *
 * Distributed under the MIT software license, see the accompanying    *
 * file COPYING or https://www.opensource.org/licenses/mit-license.php.*
 ***********************************************************************/

#ifndef SECP256K1_ECKEY_H
#define SECP256K1_ECKEY_H

#include <stddef.h>

#include "group.h"
#include "scalar.h"
#include "ecmult.h"
#include "ecmult_gen.h"

static int brksecp256k1_eckey_pubkey_parse(brksecp256k1_ge *elem, const unsigned char *pub, size_t size);
static int brksecp256k1_eckey_pubkey_serialize(brksecp256k1_ge *elem, unsigned char *pub, size_t *size, int compressed);

static int brksecp256k1_eckey_privkey_tweak_add(brksecp256k1_scalar *key, const brksecp256k1_scalar *tweak);
static int brksecp256k1_eckey_pubkey_tweak_add(brksecp256k1_ge *key, const brksecp256k1_scalar *tweak);
static int brksecp256k1_eckey_privkey_tweak_mul(brksecp256k1_scalar *key, const brksecp256k1_scalar *tweak);
static int brksecp256k1_eckey_pubkey_tweak_mul(brksecp256k1_ge *key, const brksecp256k1_scalar *tweak);

#endif /* SECP256K1_ECKEY_H */
