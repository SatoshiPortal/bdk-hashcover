// SPDX-License-Identifier: CC0-1.0

use std::str::FromStr;

use bitcoin::consensus::deserialize;
use bitcoin::hashes::hex::FromHex;
use bitcoin::{Script, TxOut};
use miniscript::descriptor::mr::{
    is_p2mr, verify_p2mr_commitment, MrKey, MrLeaf, P2MR_CONTROL_BYTE, P2MR_KEY_VERSION_ECC,
    P2MR_KEY_VERSION_SHRINCS,
};
use miniscript::{Descriptor, DescriptorPublicKey};
use serde_json::Value;

const VECTORS_JSON: &str = include_str!("data/hashcover/pq_script_assets_subset.json");

fn load_entries() -> Vec<Value> {
    serde_json::from_str(VECTORS_JSON).unwrap()
}

fn entry_witness(entry: &Value) -> Vec<Vec<u8>> {
    let outcome = entry
        .get("success")
        .or_else(|| entry.get("failure"))
        .unwrap();
    outcome["witness"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| Vec::<u8>::from_hex(h.as_str().unwrap()).unwrap())
        .collect()
}

#[test]
fn p2mr_commitments_and_leaf_scripts_match_node_vectors() {
    let entries = load_entries();
    assert_eq!(entries.len(), 16);

    let mut p2mr_count = 0usize;
    let mut accepted_count = 0usize;

    for entry in &entries {
        let comment = entry["comment"].as_str().unwrap();
        let prevouts = entry["prevouts"].as_array().unwrap();
        assert_eq!(prevouts.len(), 1);
        if !comment.starts_with("p2mr/") {
            continue;
        }
        p2mr_count += 1;

        let prevout_bytes = Vec::<u8>::from_hex(prevouts[0].as_str().unwrap()).unwrap();
        let prevout: TxOut = deserialize(&prevout_bytes).unwrap();
        assert!(is_p2mr(&prevout.script_pubkey), "{}", comment);

        let witness = entry_witness(entry);
        let script = Script::from_bytes(&witness[witness.len() - 2]);
        let control_block = &witness[witness.len() - 1];

        let verified = verify_p2mr_commitment(&prevout.script_pubkey, script, control_block);
        let expect_ok = matches!(
            comment,
            "p2mr/secp: secp256k1 key, valid signature" | "p2mr/deep: a Merkle path of 128 nodes"
        ) || comment.starts_with("p2mr/shrincs:");
        assert_eq!(verified.is_some(), expect_ok, "{}", comment);
        if expect_ok {
            accepted_count += 1;
        }

        if comment.starts_with("p2mr/secp:") || comment.starts_with("p2mr/shrincs:") {
            let leaf = MrLeaf::parse_script(script).expect("valid p2mr leaf script");
            assert!(leaf.is_single(), "{}", comment);
            assert_eq!(leaf.keys().len(), 1, "{}", comment);
            if comment.starts_with("p2mr/secp:") {
                assert!(matches!(leaf.keys()[0], MrKey::Ecc(..)), "{}", comment);
                assert_eq!(leaf.keys()[0].key_version(), P2MR_KEY_VERSION_ECC);
            } else {
                assert!(matches!(leaf.keys()[0], MrKey::Shrincs(..)), "{}", comment);
                assert_eq!(leaf.keys()[0].key_version(), P2MR_KEY_VERSION_SHRINCS);
            }
            assert_eq!(leaf.encode().as_script(), script, "{}", comment);
            if expect_ok {
                assert_eq!(verified, Some(leaf.leaf_hash()), "{}", comment);
            }
        }
    }

    assert_eq!(p2mr_count, 10);
    assert_eq!(accepted_count, 5);
}

#[test]
fn depth_zero_mr_descriptor_produces_c1_control_block_and_verifies() {
    let entries = load_entries();
    let secp_entry = entries
        .iter()
        .find(|e| e["comment"] == "p2mr/secp: secp256k1 key, valid signature")
        .unwrap();
    let shrincs_entry = entries
        .iter()
        .find(|e| e["comment"] == "p2mr/shrincs: SHRINCS key, stateless signature (5777 bytes)")
        .unwrap();

    for entry in [secp_entry, shrincs_entry] {
        let witness = entry_witness(entry);
        let leaf_script = Script::from_bytes(&witness[witness.len() - 2]);
        let leaf = MrLeaf::parse_script(leaf_script).unwrap();

        let desc_str = format!("mr({})", leaf);
        let desc = Descriptor::<DescriptorPublicKey>::from_str(&desc_str).unwrap();
        let derived = desc.at_derivation_index(0).unwrap();
        let mr = match &derived {
            Descriptor::Mr(mr) => mr,
            _ => unreachable!(),
        };
        let leaves = mr.leaves();
        assert_eq!(leaves.len(), 1);
        assert_eq!(leaves[0].depth, 0);
        assert_eq!(leaves[0].control_block, vec![P2MR_CONTROL_BYTE]);
        assert_eq!(leaves[0].script.as_script(), leaf_script);
        assert_eq!(
            verify_p2mr_commitment(
                &derived.script_pubkey(),
                &leaves[0].script,
                &leaves[0].control_block,
            ),
            Some(leaves[0].leaf_hash)
        );
    }
}
