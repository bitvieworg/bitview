#ifndef SECP256K1_BITVIEW_BATCH_IMPL_H
#define SECP256K1_BITVIEW_BATCH_IMPL_H

#include <stdlib.h>
#include <string.h>

#define BITVIEW_BATCH_CHUNK 256
#define BITVIEW_COMB_SLOTS 1024
#define BITVIEW_SEEN_SLOTS 65536

typedef struct {
    brksecp256k1_pubkey key;
    brksecp256k1_ge table[31];
    unsigned char valid;
} bitview_glv_comb_slot;

typedef struct brksecp256k1_glv_comb_cache_struct {
    bitview_glv_comb_slot slots[BITVIEW_COMB_SLOTS];
    uint64_t seen[BITVIEW_SEEN_SLOTS];
} brksecp256k1_glv_comb_cache;

brksecp256k1_glv_comb_cache *brksecp256k1_glv_comb_cache_new(void) {
    return (brksecp256k1_glv_comb_cache *)calloc(
        1, sizeof(brksecp256k1_glv_comb_cache)
    );
}

void brksecp256k1_glv_comb_cache_free(brksecp256k1_glv_comb_cache *cache) {
    free(cache);
}

static SECP256K1_INLINE uint64_t bitview_pk_hash(const brksecp256k1_pubkey *pk) {
    uint64_t a, b, c;
    memcpy(&a, pk->data, 8);
    memcpy(&b, pk->data + 24, 8);
    memcpy(&c, pk->data + 56, 8);
    a ^= b * 0x9e3779b97f4a7c15ULL;
    a ^= c * 0xbf58476d1ce4e5b9ULL;
    a ^= a >> 30;
    a *= 0xbf58476d1ce4e5b9ULL;
    a ^= a >> 27;
    a *= 0x94d049bb133111ebULL;
    a ^= a >> 31;
    return a;
}

static void bitview_comb5_build(
    brksecp256k1_ge table[31],
    const brksecp256k1_ge *p
) {
    brksecp256k1_gej tab_j[31];
    unsigned int b, k, m;

    brksecp256k1_gej_set_ge(&tab_j[0], p);
    for (b = 1; b < 5; b++) {
        brksecp256k1_gej acc = tab_j[(1u << (b - 1)) - 1];
        for (k = 0; k < 26; k++) {
            brksecp256k1_gej_double_var(&acc, &acc, NULL);
        }
        tab_j[(1u << b) - 1] = acc;
    }

    for (m = 3; m < 32; m++) {
        if ((m & (m - 1)) == 0) {
            continue;
        }
        if (m & 1u) {
            brksecp256k1_gej_add_ge_var(&tab_j[m - 1], &tab_j[m - 2], p, NULL);
        } else {
            unsigned int rest = m & (m - 1);
            unsigned int lb = m ^ rest;
            brksecp256k1_gej_add_var(&tab_j[m - 1], &tab_j[rest - 1], &tab_j[lb - 1], NULL);
        }
    }

    brksecp256k1_ge_set_all_gej_var(table, tab_j, 31);
}

static void bitview_ecmult_glv_comb5(
    brksecp256k1_gej *r,
    const brksecp256k1_ge table[31],
    const brksecp256k1_scalar *s
) {
    brksecp256k1_scalar s1, s2;
    int neg1, neg2;
    int i;

    brksecp256k1_scalar_split_lambda(&s1, &s2, s);
    neg1 = brksecp256k1_scalar_is_high(&s1);
    if (neg1) {
        brksecp256k1_scalar_negate(&s1, &s1);
    }
    neg2 = brksecp256k1_scalar_is_high(&s2);
    if (neg2) {
        brksecp256k1_scalar_negate(&s2, &s2);
    }

    brksecp256k1_gej_set_infinity(r);
    for (i = 25; i >= 0; i--) {
        unsigned int m1, m2;
        if (!brksecp256k1_gej_is_infinity(r)) {
            brksecp256k1_gej_double_var(r, r, NULL);
        }
        m1 =  brksecp256k1_scalar_get_bits_var(&s1, (unsigned int)i,        1)
           | (brksecp256k1_scalar_get_bits_var(&s1, (unsigned int)(i + 26),  1) << 1)
           | (brksecp256k1_scalar_get_bits_var(&s1, (unsigned int)(i + 52),  1) << 2)
           | (brksecp256k1_scalar_get_bits_var(&s1, (unsigned int)(i + 78),  1) << 3)
           | (brksecp256k1_scalar_get_bits_var(&s1, (unsigned int)(i + 104), 1) << 4);
        if (m1 != 0) {
            brksecp256k1_ge pt = table[m1 - 1];
            if (neg1) {
                brksecp256k1_ge_neg(&pt, &pt);
            }
            brksecp256k1_gej_add_ge_var(r, r, &pt, NULL);
        }

        m2 =  brksecp256k1_scalar_get_bits_var(&s2, (unsigned int)i,        1)
           | (brksecp256k1_scalar_get_bits_var(&s2, (unsigned int)(i + 26),  1) << 1)
           | (brksecp256k1_scalar_get_bits_var(&s2, (unsigned int)(i + 52),  1) << 2)
           | (brksecp256k1_scalar_get_bits_var(&s2, (unsigned int)(i + 78),  1) << 3)
           | (brksecp256k1_scalar_get_bits_var(&s2, (unsigned int)(i + 104), 1) << 4);
        if (m2 != 0) {
            brksecp256k1_ge pt;
            brksecp256k1_ge_mul_lambda(&pt, &table[m2 - 1]);
            if (neg2) {
                brksecp256k1_ge_neg(&pt, &pt);
            }
            brksecp256k1_gej_add_ge_var(r, r, &pt, NULL);
        }
    }
}

static void bitview_flush_combine(
    brksecp256k1_pubkey *out_pks,
    unsigned char *out_ok,
    const brksecp256k1_gej *gejs,
    const size_t *out_idx,
    size_t valid
) {
    brksecp256k1_ge ges[BITVIEW_BATCH_CHUNK];
    size_t k;

    brksecp256k1_ge_set_all_gej_var(ges, gejs, valid);
    for (k = 0; k < valid; k++) {
        size_t idx = out_idx[k];
        brksecp256k1_pubkey_save(&out_pks[idx], &ges[k]);
        out_ok[idx] = 1;
    }
}

int brksecp256k1_ec_pubkey_combine_batch_var(
    const brksecp256k1_context *ctx,
    brksecp256k1_pubkey *out_pks,
    unsigned char *out_ok,
    const brksecp256k1_pubkey *in_pks,
    const size_t *offsets,
    size_t count
) {
    brksecp256k1_gej gejs[BITVIEW_BATCH_CHUNK];
    size_t out_idx[BITVIEW_BATCH_CHUNK];
    size_t i, valid = 0;

    VERIFY_CHECK(ctx != NULL);
    if (count == 0) {
        return 1;
    }
    ARG_CHECK(out_pks != NULL);
    ARG_CHECK(out_ok != NULL);
    ARG_CHECK(offsets != NULL);

    for (i = 0; i < count; i++) {
        size_t start = offsets[i];
        size_t end = offsets[i + 1];
        size_t n;

        ARG_CHECK(end >= start);
        n = end - start;
        if (n == 0) {
            memset(&out_pks[i], 0, sizeof(out_pks[i]));
            out_ok[i] = 0;
            continue;
        }
        ARG_CHECK(in_pks != NULL);
        if (n == 1) {
            out_pks[i] = in_pks[start];
            out_ok[i] = 1;
            continue;
        }
        {
            brksecp256k1_gej sum;
            brksecp256k1_ge q;
            size_t j;
            int loaded = 1;

            if (!brksecp256k1_pubkey_load(ctx, &q, &in_pks[start])) {
                loaded = 0;
            } else {
                brksecp256k1_gej_set_ge(&sum, &q);
                for (j = start + 1; j < end; j++) {
                    if (!brksecp256k1_pubkey_load(ctx, &q, &in_pks[j])) {
                        loaded = 0;
                        break;
                    }
                    brksecp256k1_gej_add_ge_var(&sum, &sum, &q, NULL);
                }
            }
            if (!loaded || brksecp256k1_gej_is_infinity(&sum)) {
                memset(&out_pks[i], 0, sizeof(out_pks[i]));
                out_ok[i] = 0;
                continue;
            }
            gejs[valid] = sum;
            out_idx[valid] = i;
            valid++;
            if (valid == BITVIEW_BATCH_CHUNK) {
                bitview_flush_combine(out_pks, out_ok, gejs, out_idx, valid);
                valid = 0;
            }
        }
    }

    if (valid > 0) {
        bitview_flush_combine(out_pks, out_ok, gejs, out_idx, valid);
    }
    return 1;
}

static void bitview_flush_tweak_mul(
    unsigned char *out_ser33,
    unsigned char *out_ok,
    const brksecp256k1_gej *gejs,
    const size_t *out_idx,
    size_t valid
) {
    brksecp256k1_ge ges[BITVIEW_BATCH_CHUNK];
    size_t k;

    brksecp256k1_ge_set_all_gej_var(ges, gejs, valid);
    for (k = 0; k < valid; k++) {
        size_t idx = out_idx[k];
        size_t ser_len = 33;
        if (brksecp256k1_eckey_pubkey_serialize(&ges[k], out_ser33 + idx * 33, &ser_len, 1)) {
            out_ok[idx] = 1;
        } else {
            memset(out_ser33 + idx * 33, 0, 33);
            out_ok[idx] = 0;
        }
    }
}

int brksecp256k1_ec_pubkey_tweak_mul_batch_var(
    const brksecp256k1_context *ctx,
    const brksecp256k1_pubkey *pks,
    const unsigned char *tweaks32,
    unsigned char *out_ser33,
    unsigned char *out_ok,
    size_t count,
    brksecp256k1_glv_comb_cache *comb_cache
) {
    brksecp256k1_gej gejs[BITVIEW_BATCH_CHUNK];
    size_t out_idx[BITVIEW_BATCH_CHUNK];
    size_t i, valid = 0;

    VERIFY_CHECK(ctx != NULL);
    if (count == 0) {
        return 1;
    }
    ARG_CHECK(pks != NULL);
    ARG_CHECK(tweaks32 != NULL);
    ARG_CHECK(out_ser33 != NULL);
    ARG_CHECK(out_ok != NULL);

    for (i = 0; i < count; i++) {
        brksecp256k1_scalar s;
        brksecp256k1_ge a_ge;
        int overflow = 0;

        brksecp256k1_scalar_set_b32(&s, tweaks32 + i * 32, &overflow);
        if (overflow || brksecp256k1_scalar_is_zero(&s)) {
            memset(out_ser33 + i * 33, 0, 33);
            out_ok[i] = 0;
            continue;
        }
        if (!brksecp256k1_pubkey_load(ctx, &a_ge, &pks[i])) {
            memset(out_ser33 + i * 33, 0, 33);
            out_ok[i] = 0;
            continue;
        }

        if (comb_cache != NULL) {
            uint64_t h = bitview_pk_hash(&pks[i]);
            uint64_t tag = h ? h : 1;
            bitview_glv_comb_slot *slot = &comb_cache->slots[(h >> 16) & (BITVIEW_COMB_SLOTS - 1)];
            if (slot->valid && memcmp(slot->key.data, pks[i].data, 64) == 0) {
                bitview_ecmult_glv_comb5(&gejs[valid], slot->table, &s);
            } else {
                size_t seen_idx = (size_t)(h & (BITVIEW_SEEN_SLOTS - 1));
                if (comb_cache->seen[seen_idx] == tag) {
                    bitview_comb5_build(slot->table, &a_ge);
                    slot->key = pks[i];
                    slot->valid = 1;
                    bitview_ecmult_glv_comb5(&gejs[valid], slot->table, &s);
                } else {
                    brksecp256k1_gej a_j;
                    comb_cache->seen[seen_idx] = tag;
                    brksecp256k1_gej_set_ge(&a_j, &a_ge);
                    brksecp256k1_ecmult(&gejs[valid], &a_j, &s, NULL);
                }
            }
        } else {
            brksecp256k1_gej a_j;
            brksecp256k1_gej_set_ge(&a_j, &a_ge);
            brksecp256k1_ecmult(&gejs[valid], &a_j, &s, NULL);
        }

        if (brksecp256k1_gej_is_infinity(&gejs[valid])) {
            memset(out_ser33 + i * 33, 0, 33);
            out_ok[i] = 0;
            continue;
        }
        out_idx[valid] = i;
        valid++;
        if (valid == BITVIEW_BATCH_CHUNK) {
            bitview_flush_tweak_mul(out_ser33, out_ok, gejs, out_idx, valid);
            valid = 0;
        }
    }

    if (valid > 0) {
        bitview_flush_tweak_mul(out_ser33, out_ok, gejs, out_idx, valid);
    }
    return 1;
}

#endif /* SECP256K1_BITVIEW_BATCH_IMPL_H */
