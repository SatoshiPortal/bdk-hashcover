# BIP 360 Test Vectors (Construction)

Source: `https://github.com/bitcoin/bips`, commit `c1adae92e056679a24d0849d46a9909e5f3cbf93`, folder `bip-0360/ref-impl/common/tests/data/`.

Files (unchanged from upstream):

- `p2mr_construction.json` (SHA-256 `ff5aa68096f02e2178c7101335a748aa5ca0ebe435e5fea8867157576d8b9ddf`)
- `p2mr_pqc_construction.json` (SHA-256 `a576c784a52dcd0cf93437c2783dffd34a622cff2c4dfbc61d319eeccc16f758`)

## License

BIP 360 is licensed under the 3-clause BSD license:

```text
Copyright (c) the authors of BIP 360

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software without
   specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## Vectors not fully checked

### `p2mr_construction.json`

- `p2mr_misuse_v2_witness_version_with_pubkey_error`: `Mr` has no internal-pubkey field; parser rejection is checked on the closest `mr(KEY)` and `mr(KEY,TREE)` descriptors, and the hypothetical tweaked pubkey is not checked.
- `p2mr_null_or_missing_script_tree_error`: `MrTree` cannot represent an empty tree; parser rejection is checked on `mr()`.
- `p2mr_different_version_leaves` (leaf 1, `leafVersion` `250` / `0xfa`): other leaf version: rejected on purpose (`verify_p2mr_commitment` returns `None`; leaf 0 is checked via `verify_p2mr_commitment`, and full tree/address construction is not checked via `MrTree`).
- `p2mr_simple_lightning_contract`: non-`pk_mr` Tapscript leaves cannot be constructed via `MrLeaf`/`MrTree` (only `0xc0` commitments are checked via `verify_p2mr_commitment`).
- `p2mr_two_leaf_same_version`: leaf 1 pushes raw data and cannot be constructed via `MrLeaf`/`MrTree` (only `0xc0` commitments are checked via `verify_p2mr_commitment`).

### `p2mr_pqc_construction.json`

- `p2mr_missing_leaf_script_tree_error`: `MrTree` cannot represent an empty tree; parser rejection is checked on `mr()`.
- `p2mr_single_leaf_script_tree`: `OP_SUBSTR` leaf cannot be constructed via `MrLeaf`/`MrTree` (only the `0xc0` commitment is checked via `verify_p2mr_commitment`).
- `p2mr_different_version_leaves` (leaf 1, `leafVersion` `250` / `0xfa`): other leaf version: rejected on purpose (`verify_p2mr_commitment` returns `None`; leaf 0 is checked via `verify_p2mr_commitment`, and full tree/address construction is not checked via `MrTree`).
- `p2mr_simple_lightning_contract`: `OP_SUBSTR` leaves cannot be constructed via `MrLeaf`/`MrTree` (only `0xc0` commitments are checked via `verify_p2mr_commitment`).
- `p2mr_two_leaf_same_version`: `OP_SUBSTR` and data-push leaves cannot be constructed via `MrLeaf`/`MrTree` (only `0xc0` commitments are checked via `verify_p2mr_commitment`).
- `p2mr_three_leaf_complex`: `OP_SUBSTR` leaves cannot be constructed via `MrLeaf`/`MrTree` (only `0xc0` commitments are checked via `verify_p2mr_commitment`).
- `p2mr_three_leaf_alternative`: `OP_SUBSTR` leaves cannot be constructed via `MrLeaf`/`MrTree` (only `0xc0` commitments are checked via `verify_p2mr_commitment`).
