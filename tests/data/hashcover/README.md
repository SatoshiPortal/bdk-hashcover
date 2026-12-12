# Hashcover Script Assets Subset

Source: `bitcoin-hashcover/bitcoin` (`p2mr-checkshrincs`), commit
`81b42da2ec52a6f0a7514cc5867e3a6d68ec232b`, `src/test/data/pq_script_assets.json`
(SHA-256 `c7c06f3b206dbc9cdab6c88ba3c9620e5bbba920b13ec8301441d441b4467642`).

Subset file: `pq_script_assets_subset.json`
(SHA-256 `0974c274faeefacd27404f3a66978f56622f55ad5550d751b11d6e3113bff408`),
containing the 16 entries selected by `comment`:

1. `p2mr/secp: secp256k1 key, valid signature`
2. `p2mr/secp: lowest bit of the control byte unset`
3. `p2mr/secp: control block of 1 + 32m + 1 bytes`
4. `p2mr/secp: control block with a Taproot internal key`
5. `p2mr/secp: Merkle path of another leaf`
6. `p2mr/shrincs: SHRINCS key, stateful signature`
7. `p2mr/shrincs: SHRINCS key, stateless signature (5777 bytes)`
8. `p2mr/shrincs: SHRINCS key, invalid signature`
9. `p2mr/deep: a Merkle path of 128 nodes`
10. `p2mr/deep: a Merkle path of 129 nodes`
11. `checkshrincs/single: stateful signature, SIGHASH_DEFAULT`
12. `checkshrincs/single: stateless signature (5777 bytes)`
13. `checkshrincs/single: altered byte`
14. `checkshrincs/single: signature over key_version 0`
15. `checkshrincs/single: signature with an empty context`
16. `checkshrincs/single: signature by another key`
