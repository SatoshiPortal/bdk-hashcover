![Build](https://github.com/rust-bitcoin/rust-miniscript/workflows/Continuous%20integration/badge.svg)

**Minimum Supported Rust Version:** 1.56.1

# Miniscript

Library for handling [Miniscript](http://bitcoin.sipa.be/miniscript/),
which is a subset of Bitcoin Script designed to support simple and general
tooling. Miniscripts represent threshold circuits of spending conditions,
and can therefore be easily visualized or serialized as human-readable
strings.

## High-Level Features

This library supports

* [Output descriptors](https://github.com/bitcoin/bitcoin/blob/master/doc/descriptors.md)
including embedded Miniscripts
* Parsing and serializing descriptors to a human-readable string format
* Compilation of abstract spending policies to Miniscript (enabled by the
`compiler` flag)
* Semantic analysis of Miniscripts and spending policies, with user-defined
public key types
* Encoding and decoding Miniscript as Bitcoin Script, given key types that
are convertible to `bitcoin::PublicKey`
* Determining satisfiability, and optimal witnesses, for a given descriptor;
completing an unsigned `bitcoin::TxIn` with appropriate data
* Determining the specific keys, hash preimages and timelocks used to spend
coins in a given Bitcoin transaction
* `no_std` support enabled by disabling the `default-features` and enabling
`"no-std"`. See `embedded/` for an example.

More information can be found in [the documentation](https://docs.rs/miniscript)
or in [the `examples/` directory](https://github.com/rust-bitcoin/rust-miniscript/tree/master/examples)

## Pay-to-Merkle-Root with SHRINCS and secp256k1 (`hashcover` fork)

This branch adds the `mr()` descriptor ([BIP 360](https://github.com/bitcoin/bips/blob/master/bip-0360.mediawiki),
witness version 2) following the `hashcover` consensus rules: `OP_2 <32-byte Merkle root>` with no
internal key or key-path spend, tapscript leaf version `0xc0`, and `0xc1 || path` control blocks
of depth `0..=128` (depth-0 single-leaf trees such as `mr(pk_mr(...))` are valid).

```text
mr(pk_mr(shrincs(8f2a...)))                                          single-leaf SHRINCS
mr({multi_mr(2,79be...,shrincs(8f2a...)),pk_mr(shrincs(9a1b...))})   2-of-2 ECC+SHRINCS, or fallback
```

| Key syntax | Pushed bytes | Leaf opcode(s) | `key_version` | Witness signature sizes |
|:--|:--|:--|:--|:--|
| `<64 hex>` (x-only secp256k1) | 32 | `OP_CHECKSIG`, `OP_CHECKSIGADD` | `0x00` | 64 B (`SIGHASH_DEFAULT`) or 65 B |
| `shrincs(<96 hex>)` | 48 (no type byte) | `OP_CHECKSHRINCS` (`0xd2`), `OP_CHECKSHRINCSADD` (`0xd4`) | `0x03` | 5777 B (stateless) or 548..=4619 B (stateful), +1 if explicit sighash |

* **Leaves**: `pk_mr(KEY)` and `multi_mr(k,KEY_1,...,KEY_n)`; `multi_mr` may mix x-only ECC and
  SHRINCS keys. Every leaf uses version `0xc0` and cannot pair a 48-byte key with `OP_CHECKSIG*` or
  a 32-byte key with `OP_CHECKSHRINCS*`.
* **Miniscript support**: a P2MR leaf can only be one of these two forms. Other miniscript, such as
  timelocks (`older`, `after`), hash locks and `and`/`or` combinations, is not supported inside
  `mr()`. Every other descriptor type works as in rust-miniscript 12.3.8.
* **Keys and signing**: ECC keys may be x-only keys or extended public keys with an optional
  origin, a non-hardened wildcard `/*` or a multipath step `<0;1>/*`; SHRINCS keys are concrete. A
  `Satisfier` supplies signatures via `lookup_mr_sig`, and `max_weight_to_satisfy_with_shrincs_sig_size`
  accepts the exact witness SHRINCS signature size. For PSBTs, proprietary input fields under prefix
  `p2mr` store `control_block -> script` (subtype `0x00`) and
  `pubkey_bytes || tapleaf_hash -> witness_sig` (subtype `0x01`), and `tap_key_origins` records the
  origin of each extended ECC key.
* **Leaf version `0xc0` only**: under `hashcover`, leaf versions other than `0xc0` succeed without
  being executed, so outputs that use them can be spent by anyone. This fork builds only `0xc0`
  leaves.

**Do not use this with real funds.** See the `descriptor::mr` module documentation for details.

**Credits.** The `mr()` descriptor was written by Portland.HODL for
[shrincsnet/rust-miniscript-dev](https://github.com/shrincsnet/rust-miniscript-dev) and adapted here to
the `hashcover` rules. P2MR (BIP 360) is specified by Hunter Beast, Ethan Heilman and Isabel Foxen
Duke; SHRINCS by conduition, Ethan Heilman, Mikhail Kudinov, Oleksandr Kurbatov, Jonas Nick and
remix7531; `OP_CHECKSHRINCS` by Brandon Black. The test vectors come from the Hashcover node
([bitcoin-hashcover/bitcoin](https://github.com/bitcoin-hashcover/bitcoin)). rust-miniscript is by its
contributors.

## Building

The cargo feature `std` is enabled by default. At least one of the features `std` or `no-std` or both must be enabled.

Enabling the `no-std` feature does not disable `std`. To disable the `std` feature you must disable default features. The `no-std` feature only enables additional features required for this crate to be usable without `std`. Both can be enabled without conflict.

## Minimum Supported Rust Version (MSRV)

This library should always compile with any combination of features on **Rust 1.56.1**.

Some dependencies do not play nicely with our MSRV, if you are running the tests
you may need to pin some dependencies. See `./contrib/test.sh` for current pinning.

## Contributing

Contributions are generally welcome. If you intend to make larger changes please
discuss them in an issue before PRing them to avoid duplicate work and
architectural mismatches. If you have any questions or ideas you want to discuss
please join us in
[##miniscript](https://web.libera.chat/?channels=##miniscript) on Libera.

## Benchmarks

We use a custom Rust compiler configuration conditional to guard the bench mark code. To run the
bench marks use: `RUSTFLAGS='--cfg=bench' cargo +nightly bench`.


## Release Notes

See [CHANGELOG.md](CHANGELOG.md).


## Licensing

The code in this project is licensed under the [Creative Commons CC0 1.0
Universal license](LICENSE). We use the [SPDX license list](https://spdx.org/licenses/) and [SPDX
IDs](https://spdx.dev/ids/).
