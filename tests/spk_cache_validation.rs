use bdk_wallet::{KeychainKind, LoadError, LoadMismatch, Wallet};
use bitcoin::Network;
use miniscript::{Descriptor, DescriptorPublicKey};
use std::str::FromStr;

const DESC: &str = "wpkh(tpubD6NzVbkrYhZ4Xferm7Pz4VnjdcDPFyjVu5K4iZXQ4pVN8Cks4pHVowTBXBKRhX64pkRyJZJN5xAKj4UDNnLPb5p2sSKXhewoYx5GbTdUFWq/0/*)";
const OTHER: &str = "wpkh(tpubDC2Qwo2TFsaNC4ju8nrUJ9mqVT3eSgdmy1yPqhgkjwmke3PRXutNGRYAUo6RCHTcVQaDR3ohNU9we59brGHuEKPvH1ags2nevW5opEE9Z5Q/0/*)";

#[test]
fn load_rejects_mismatched_spk_cache_for_checked_descriptor() {
    let mut wallet = Wallet::create_single(DESC)
        .network(Network::Regtest)
        .use_spk_cache(true)
        .create_wallet_no_persist()
        .unwrap();
    let expected = wallet
        .peek_address(KeychainKind::External, 0)
        .script_pubkey();
    wallet.reveal_next_address(KeychainKind::External);
    let valid_changeset = wallet.take_staged().unwrap();

    // Valid cache loads cleanly.
    let loaded = Wallet::load()
        .descriptor(KeychainKind::External, Some(DESC))
        .use_spk_cache(true)
        .load_wallet_no_persist(valid_changeset.clone())
        .unwrap()
        .unwrap();
    assert_eq!(
        loaded
            .peek_address(KeychainKind::External, 0)
            .script_pubkey(),
        expected
    );

    // Tampered cache is rejected instead of returning wrong addresses or panicking.
    let mut tampered = valid_changeset;
    let other: Descriptor<DescriptorPublicKey> = Descriptor::from_str(OTHER).unwrap();
    for spks in tampered.indexer.spk_cache.values_mut() {
        for (i, spk) in spks.iter_mut() {
            *spk = other.at_derivation_index(*i).unwrap().script_pubkey();
        }
    }

    let err = Wallet::load()
        .descriptor(KeychainKind::External, Some(DESC))
        .use_spk_cache(true)
        .load_wallet_no_persist(tampered)
        .unwrap_err();
    assert!(matches!(
        err,
        LoadError::Mismatch(LoadMismatch::SpkCache {
            keychain: KeychainKind::External,
            ..
        })
    ));
}
