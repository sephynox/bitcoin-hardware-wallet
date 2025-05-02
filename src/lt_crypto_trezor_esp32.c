/**
 * @file lt_crypto_trezor_esp32.c
 * @brief ESP32 implementation of Trezor crypto functions for libtropic
 */

#include <stdint.h>
#include <stddef.h>
#include <string.h>

// Use Trezor crypto implementation
#define LT_USE_TREZOR_CRYPTO 1

#ifdef LT_USE_TREZOR_CRYPTO
// AESGCM includes
#include "aes/aes.h"
#include "aes/aesgcm.h"
#include "lt_aesgcm.h"
#include "libtropic_common.h"

// SHA256 includes
#include "memzero.h"
#include "hasher.h"
#include "sha2.h"
#include "hmac.h"
#include "lt_sha256.h"

// ED25519 and X25519 includes
#include "ed25519-donna/ed25519-donna.h"
#include "ed25519-donna/ed25519.h"
#include "ed25519-donna/ed25519-hash-custom.h"
#include "rand.h"
#include "lt_x25519.h"
#include "lt_ed25519.h"

// AESGCM implementation
int lt_aesgcm_init_and_key(void *ctx,
						   const uint8_t *key,
						   uint32_t key_len)
{
	gcm_ctx *_ctx = (gcm_ctx *)ctx;

	int ret = gcm_init_and_key(key, key_len, _ctx);
	if (ret != RETURN_GOOD)
	{
		return LT_FAIL;
	}
	return LT_OK;
}

int lt_aesgcm_encrypt(void *ctx,
					  const uint8_t *iv,
					  uint32_t iv_len,
					  const uint8_t *aad,
					  uint32_t aad_len,
					  uint8_t *msg,
					  uint32_t msg_len,
					  uint8_t *tag,
					  uint32_t tag_len)
{
	gcm_ctx *_ctx = (gcm_ctx *)ctx;

	int ret = gcm_encrypt_message(iv, iv_len, aad, aad_len, msg, msg_len, tag, tag_len, _ctx);
	if (ret != RETURN_GOOD)
	{
		return LT_FAIL;
	}

	return LT_OK;
}

int lt_aesgcm_decrypt(void *ctx,
					  const uint8_t *iv,
					  uint32_t iv_len,
					  const uint8_t *aad,
					  uint32_t aad_len,
					  uint8_t *msg,
					  uint32_t msg_len,
					  const uint8_t *tag,
					  uint32_t tag_len)
{
	gcm_ctx *_ctx = (gcm_ctx *)ctx;

	int ret = gcm_decrypt_message(iv, iv_len, aad, aad_len, msg, msg_len, tag, tag_len, _ctx);
	if (ret != RETURN_GOOD)
	{
		return LT_FAIL;
	}

	return LT_OK;
}

int lt_aesgcm_end(void *ctx)
{
	gcm_ctx *_ctx = (gcm_ctx *)ctx;
	int ret = gcm_end(_ctx);
	if (ret != RETURN_GOOD)
	{
		return LT_FAIL;
	}
	return LT_OK;
}

// SHA256 implementation
void lt_sha256_init(void *ctx)
{
	Hasher *h = (Hasher *)ctx;
	memset(h, 0, sizeof(Hasher));
}

void lt_sha256_start(void *ctx)
{
	Hasher *h = (Hasher *)ctx;
	hasher_InitParam(h, HASHER_SHA2, NULL, 0);
}

void lt_sha256_update(void *ctx, const uint8_t *input, size_t len)
{
	Hasher *h = (Hasher *)ctx;
	hasher_Update(h, input, len);
}

void lt_sha256_finish(void *ctx, uint8_t *output)
{
	Hasher *h = (Hasher *)ctx;
	hasher_Final(h, output);
}

void lt_hmac_sha256(const uint8_t *key, size_t keylen,
					const uint8_t *input, size_t ilen,
					uint8_t *output)
{
	hmac_sha256(key, keylen, input, ilen, output);
}

// ED25519 implementation
int lt_ed25519_sign_open(const uint8_t *msg, const uint16_t msg_len, const uint8_t *pubkey, const uint8_t *rs)
{
	return ed25519_sign_open(msg, msg_len, pubkey, rs);
}

// X25519 implementation
void lt_X25519(const uint8_t *priv, const uint8_t *pub, uint8_t *secret)
{
	curve25519_scalarmult(secret, priv, pub);
}

void lt_X25519_scalarmult(const uint8_t *sk, uint8_t *pk)
{
	curve25519_scalarmult_basepoint(pk, sk);
}

#endif // LT_USE_TREZOR_CRYPTO
