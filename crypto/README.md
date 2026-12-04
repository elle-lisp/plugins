# elle-crypto

<!-- audited: 2026-12-04 -->

A crypto plugin for Elle. It provides SHA-2 hashes, HMAC, HKDF, Ed25519
signatures, X25519 key agreement, XChaCha20-Poly1305 and AES-256-GCM
encryption, and the post-quantum ML-KEM key encapsulation and ML-DSA
signatures. [Backends](#backends) names the library behind each.

## Building

Built as part of the workspace:

```sh
cargo build --workspace
```

Produces `target/debug/libelle_crypto.so` (or `target/release/libelle_crypto.so`).

## Usage

```lisp
(import-file "path/to/libelle_crypto.so")

(bytes->hex (crypto/sha256 "hello"))
;; => "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"

(bytes->hex (crypto/hmac-sha256 "key" "message"))
;; => "6e9ef29b75fffc5b7abae527d58fdadb2fe42e7219011976917343065f58ed4a"

(def seed (random/csprng-bytes 32))
(def pk (crypto/ed25519-public seed))
(def sig (crypto/ed25519-sign seed "message"))
(crypto/ed25519-verify pk "message" sig)
;; => true

(def bob (crypto/ml-kem-keygen :ml-kem-768))
(def sent (crypto/ml-kem-encapsulate :ml-kem-768 (get bob :public)))
(= (crypto/ml-kem-decapsulate :ml-kem-768 (get bob :secret) (get sent :ciphertext))
   (get sent :shared))
;; => true
```

## Primitives

### Hash functions

All accept string, bytes, or @bytes input.

| Name | Output size | Description |
|------|-------------|-------------|
| `crypto/sha224` | 28 bytes | SHA-224 hash |
| `crypto/sha256` | 32 bytes | SHA-256 hash |
| `crypto/sha384` | 48 bytes | SHA-384 hash |
| `crypto/sha512` | 64 bytes | SHA-512 hash |
| `crypto/sha512-224` | 28 bytes | SHA-512/224 (SHA-512 truncated to 224 bits) |
| `crypto/sha512-256` | 32 bytes | SHA-512/256 (SHA-512 truncated to 256 bits) |

### HMAC functions

All take (key, message) where each is string, bytes, or blob.

| Name | Output size | Description |
|------|-------------|-------------|
| `crypto/hmac-sha224` | 28 bytes | HMAC-SHA224 |
| `crypto/hmac-sha256` | 32 bytes | HMAC-SHA256 |
| `crypto/hmac-sha384` | 48 bytes | HMAC-SHA384 |
| `crypto/hmac-sha512` | 64 bytes | HMAC-SHA512 |
| `crypto/hmac-sha512-224` | 28 bytes | HMAC-SHA512/224 |
| `crypto/hmac-sha512-256` | 32 bytes | HMAC-SHA512/256 |

### Ed25519 signatures

A seed is the 32-byte private key of RFC 8032. A seed or a public key
must be exactly 32 bytes, and a signature exactly 64 bytes; any other
length is a `:range-error`. A message is a string or bytes of any length.

| Name | Arguments | Output | Description |
|------|-----------|--------|-------------|
| `crypto/ed25519-public` | seed | 32 bytes | the public key of a seed |
| `crypto/ed25519-sign` | seed, message | 64 bytes | the signature of message under the seed |
| `crypto/ed25519-verify` | public-key, message, signature | boolean | true when the signature is valid for message under the public key |

`crypto/ed25519-verify` answers `false` for a signature that does not
verify, and raises only for an argument of the wrong length or type.

### HKDF

`crypto/hkdf-sha256` and `crypto/hkdf-sha384` are the HKDF of RFC 5869
over SHA-256 and SHA-384. Each extracts a key from `ikm` and `salt`, then
expands it under `info` to `length` bytes. An empty `salt` is the salt of
zeros that RFC 5869 defines. Each of `ikm`, `salt` and `info` is a string
or bytes.

| Name | Arguments | Output | Description |
|------|-----------|--------|-------------|
| `crypto/hkdf-sha256` | ikm, salt, info, length | `length` bytes, at most 8160 (255 × 32) | key material derived from ikm |
| `crypto/hkdf-sha384` | ikm, salt, info, length | `length` bytes, at most 12240 (255 × 48) | key material derived from ikm |

A `length` that is not an integer is a `:type-error`. A `length` below 0 or
above the maximum is a `:range-error`.

### X25519 key agreement

A secret and a public key are each exactly 32 bytes. Any other length is a
`:range-error`. Each side computes `crypto/x25519` from its own secret and
the other side's public key, and both get the same 32 bytes (RFC 7748).

| Name | Arguments | Output | Description |
|------|-----------|--------|-------------|
| `crypto/x25519-public` | secret | 32 bytes | the public key of a secret |
| `crypto/x25519` | secret, public-key | 32 bytes | the shared secret of the two keys |

A public key of small order gives a shared secret of all zeros, which
anyone can compute. `crypto/x25519` raises a `:value-error` for such a key,
rather than answer that secret. Pass the shared secret through
`crypto/hkdf-sha256` before you use it as a key.

### Authenticated encryption

XChaCha20-Poly1305 and AES-256-GCM are AEADs. Each encrypts a message, and
authenticates the message together with associated data that travels in
the clear. The plaintext, the ciphertext and the associated data are
strings or bytes of any length. A key or a nonce of the wrong length is a
`:range-error`.

| Name | Arguments | Output | Description |
|------|-----------|--------|-------------|
| `crypto/xchacha20poly1305-seal` | key, nonce, plaintext, aad | bytes | the ciphertext, followed by its 16-byte tag |
| `crypto/xchacha20poly1305-open` | key, nonce, ciphertext, aad | bytes or nil | the plaintext, or nil when the ciphertext does not authenticate |
| `crypto/aes256gcm-seal` | key, nonce, plaintext, aad | bytes | the ciphertext, followed by its 16-byte tag |
| `crypto/aes256gcm-open` | key, nonce, ciphertext, aad | bytes or nil | the plaintext, or nil when the ciphertext does not authenticate |

| Cipher | Key | Nonce |
|--------|-----|-------|
| XChaCha20-Poly1305 | 32 bytes | 24 bytes |
| AES-256-GCM | 32 bytes | 12 bytes |

An open answers `nil` for a wrong key, a wrong nonce, other associated
data, or a ciphertext changed in any byte. It raises only for an argument
of the wrong length or type.

Never seal two messages under one key with one nonce. Under AES-256-GCM a
repeat reveals the authentication key, so anyone can then forge messages.
A random 24-byte XChaCha20-Poly1305 nonce from `random/csprng-bytes` makes
a repeat negligible. A random 12-byte AES-256-GCM nonce does so only up to
about 2^32 messages under one key. Past that, count the nonce, or choose
XChaCha20-Poly1305.

### ML-KEM key encapsulation

ML-KEM (FIPS 203) gives two parties a shared secret that resists a
quantum computer. The receiver makes a key pair and publishes the public
half. The sender encapsulates against that public key, and gets a
ciphertext to send and a 32-byte shared secret to keep. The receiver
decapsulates the ciphertext with the secret half and gets the same 32
bytes.

The first argument names the parameter set with a keyword:

| Set | Public key | Secret key | Ciphertext | Strength |
|-----|------------|------------|------------|----------|
| `:ml-kem-512` | 800 bytes | 1632 bytes | 768 bytes | NIST category 1 |
| `:ml-kem-768` | 1184 bytes | 2400 bytes | 1088 bytes | NIST category 3 |
| `:ml-kem-1024` | 1568 bytes | 3168 bytes | 1568 bytes | NIST category 5, as CNSA 2.0 requires |

| Name | Arguments | Output | Description |
|------|-----------|--------|-------------|
| `crypto/ml-kem-keygen` | set | `{:public :secret}` | a new key pair from fresh randomness |
| `crypto/ml-kem-encapsulate` | set, public-key | `{:ciphertext :shared}` | a ciphertext and its 32-byte shared secret, from fresh randomness |
| `crypto/ml-kem-decapsulate` | set, secret-key, ciphertext | 32 bytes | the shared secret the ciphertext carries |

The secret key is the decapsulation key of FIPS 203 in its full form,
which embeds the public key. The plugin cannot rebuild a key pair from a
64-byte seed, so keep the whole secret key.

A set that is not a keyword is a `:type-error`, and a keyword that names
no set is a `:value-error`. A key or a ciphertext of the wrong length for
the set is a `:range-error`. A public key that fails the modulus check of
FIPS 203 §7.2 is a `:value-error`. A secret key whose embedded hash fails
the check of FIPS 203 §7.3 is a `:value-error`.

`crypto/ml-kem-decapsulate` never raises for a ciphertext of the right
length. A changed ciphertext gives 32 bytes that differ from the sender's
secret (the implicit rejection of FIPS 203). So the two parties learn of
a mismatch only when they use the secret, as when an AEAD open answers
`nil`. Pass the shared secret through `crypto/hkdf-sha384` before you use
it as a key.

### ML-DSA signatures

ML-DSA (FIPS 204) signs messages and resists a quantum computer. A seed
is the 32-byte ξ of FIPS 204, from which the key pair is derived. A
message is a string or bytes of any length. The signature is the pure
ML-DSA of FIPS 204 §5.2 with an empty context string.

The first argument names the parameter set with a keyword:

| Set | Public key | Signature | Strength |
|-----|------------|-----------|----------|
| `:ml-dsa-44` | 1312 bytes | 2420 bytes | NIST category 2 |
| `:ml-dsa-65` | 1952 bytes | 3309 bytes | NIST category 3 |
| `:ml-dsa-87` | 2592 bytes | 4627 bytes | NIST category 5, as CNSA 2.0 requires |

| Name | Arguments | Output | Description |
|------|-----------|--------|-------------|
| `crypto/ml-dsa-public` | set, seed | bytes | the public key of a seed |
| `crypto/ml-dsa-sign` | set, seed, message | bytes | the signature of message under the seed |
| `crypto/ml-dsa-verify` | set, public-key, message, signature | boolean | true when the signature is valid for message under the public key |

Signing is hedged: each call mixes fresh randomness into the signature,
so two signatures of one message differ, and each verifies.

A set that is not a keyword is a `:type-error`, and a keyword that names
no set is a `:value-error`. A seed other than 32 bytes, or a public key or
a signature of the wrong length for the set, is a `:range-error`.
`crypto/ml-dsa-verify` answers `false` for a signature that does not
verify.

## Backends

Each family of primitives calls one library. The RustCrypto `ml-kem` and
`ml-dsa` crates state that they have never been independently audited, so
the post-quantum families use AWS-LC through `aws-lc-rs`. The other
families use the RustCrypto and dalek crates.

| Family | Library |
|--------|---------|
| SHA-2, HMAC, HKDF | RustCrypto `sha2`, `hmac`, `hkdf` |
| Ed25519, X25519 | dalek `ed25519-dalek`, `x25519-dalek` |
| XChaCha20-Poly1305, AES-256-GCM | RustCrypto `chacha20poly1305`, `aes-gcm` |
| ML-KEM, ML-DSA | `aws-lc-rs` |

A failure inside a library that is not one of the errors above, such as a
random number generator that fails, is a `:crypto-error`.

The library behind a family can change without a change to any primitive.
`src/backend/` holds one file per family, and only those files name a
library.
