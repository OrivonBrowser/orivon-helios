#[path = "support/metadata.rs"]
mod metadata;
use alloy::{
    eips::eip4844::fake_exponential,
    rpc::types::{Block, Transaction, TransactionReceipt},
};
use helios_common::network_spec::NetworkSpec;
use helios_core::execution::proof::{verify_authenticated_block_receipts, verify_block_receipts};
use helios_ethereum::spec::Ethereum;
use metadata::{envelopes, fixture, forks};

#[test]
fn active_ethereum_networks_use_their_own_bpo_activation_times() {
    use helios_ethereum::config::networks::Network;
    // Mainnet EIP-8134/8135; testnet times from go-ethereum's network configs.
    for (network, bpo1, bpo2) in [
        (Network::Mainnet, 1765290071, 1767747671),
        (Network::Sepolia, 1761017184, 1761607008),
        (Network::Hoodi, 1762365720, 1762955544),
    ] {
        let schedule = network.to_base_config().execution_forks;
        for (time, expected) in [
            (bpo1 - 1, 5007716),
            (bpo1, 8346193),
            (bpo2 - 1, 8346193),
            (bpo2, 11684671),
        ] {
            assert_eq!(
                schedule.get_blob_base_fee_update_fraction(time),
                expected,
                "{network} at {time}"
            );
        }
    }
}
#[test]
fn all_types_creation_failure_forks_and_global_log_indices() {
    for (timestamp, denominator) in [
        (1710338135, 3338477),
        (1746612311, 5007716),
        (1764798551, 5007716),
    ] {
        for create in [false, true] {
            for success in [false, true] {
                let (block, receipts) =
                    fixture(envelopes(create), timestamp, denominator, 3, success);
                verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &forks())
                    .unwrap();
                let mut forged = receipts.clone();
                forged[1].gas_used += 1;
                verify_block_receipts::<Ethereum>(&forged, &block).unwrap();
                assert!(
                    verify_authenticated_block_receipts::<Ethereum>(&forged, &block, &forks())
                        .is_err()
                );
                let mut forged = receipts.clone();
                forged[1]
                    .inner
                    .as_receipt_with_bloom_mut()
                    .unwrap()
                    .receipt
                    .logs[0]
                    .log_index = Some(0);
                verify_block_receipts::<Ethereum>(&forged, &block).unwrap();
                assert!(
                    verify_authenticated_block_receipts::<Ethereum>(&forged, &block, &forks())
                        .is_err()
                );
            }
        }
    }
    let (block, receipts) = fixture(vec![], 1746612311, 5007716, 0, true);
    verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &forks()).unwrap();
}

#[test]
fn bpo1_correct_blob_fee_must_be_accepted() {
    let (block, receipts) = fixture(envelopes(false), 1765290071, 8346193, 1, true);
    assert_eq!(receipts[3].blob_gas_price, Some(10));
    verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &forks()).unwrap();
}

#[test]
fn bpo2_correct_blob_fee_must_be_accepted() {
    let (block, receipts) = fixture(envelopes(false), 1767747671, 11684671, 1, true);
    assert_eq!(receipts[3].blob_gas_price, Some(5));
    verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &forks()).unwrap();
}

#[test]
fn bpo2_forged_prague_blob_fee_must_be_rejected() {
    let (block, mut receipts) = fixture(envelopes(false), 1767747671, 11684671, 1, true);
    let original = Ethereum::encode_receipt(&receipts[3]);
    receipts[3].blob_gas_price = Some(fake_exponential(1, 20_000_000, 5007716));
    assert_eq!(original, Ethereum::encode_receipt(&receipts[3]));
    assert!(
        verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &forks()).is_err(),
        "accepted forged blobGasPrice=54 when the correct BPO2 price is 5"
    );
}

#[test]
fn real_mainnet_bpo2_block_receipts_must_be_accepted() {
    let mut block: Block<Transaction> =
        serde_json::from_str(include_str!("../../tests/testdata/rpc/bpo2/block.json")).unwrap();
    let receipts: Vec<TransactionReceipt> =
        serde_json::from_str(include_str!("../../tests/testdata/rpc/bpo2/receipts.json")).unwrap();
    assert!(
        Ethereum::validate_block(&mut block, true),
        "real block body and tx metadata failed validation"
    );
    verify_block_receipts::<Ethereum>(&receipts, &block).unwrap();
    for receipt in &receipts {
        if let Some(price) = receipt.blob_gas_price {
            let excess = block.header.excess_blob_gas.unwrap() as u128;
            assert_eq!(price, fake_exponential(1, excess, 11684671));
            assert_ne!(price, fake_exponential(1, excess, 5007716));
        }
    }
    verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &forks()).unwrap();
}

/// Gnosis Chain's blob base fee has a floor of 1 gwei where Ethereum's is 1 wei, and its servers report receipts accordingly.
fn gnosis_forks() -> helios_common::fork_schedule::ForkSchedule {
    helios_ethereum::config::networks::Network::Gnosis
        .to_base_config()
        .execution_forks
}

/// Gnosis Chain's `BLOB_GASPRICE_UPDATE_FRACTION`, in Cancun and in Prague: its blob target is 1 and its maximum 2, so the price moves slower than Ethereum's.
/// Primary sources: the `blobSchedule` of Nethermind's `gnosis.json` and `network-upgrades/dencun.md` and `pectra.md` of gnosischain/specs.
const GNOSIS_FRACTION: u128 = 1_112_826;

/// A block with blob gas in excess is priced by the chain's own fraction, in each fork a Gnosis block can be in, and a receipt priced by Ethereum's is refused.
#[test]
fn gnosis_prices_blob_gas_with_its_own_update_fraction() {
    let gnosis = gnosis_forks();
    // Cancun began at 1710181820 on Gnosis Chain, Prague at 1746021820 and Osaka at 1776168380.
    for (timestamp, ethereum) in [(1710338135, 3338477), (1746612311, 5007716), (1776168380, 5007716)] {
        assert_eq!(gnosis.get_blob_base_fee_update_fraction(timestamp), GNOSIS_FRACTION as u64);
        let (block, mut receipts) = fixture(envelopes(false), timestamp, ethereum, 1, true);
        let excess = block.header.excess_blob_gas.unwrap() as u128;
        assert!(excess > 0);
        receipts[3].blob_gas_price = Some(fake_exponential(1_000_000_000, excess, GNOSIS_FRACTION));
        verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &gnosis).unwrap();
        receipts[3].blob_gas_price = Some(fake_exponential(1_000_000_000, excess, ethereum as u128));
        assert!(
            verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &gnosis).is_err(),
            "a receipt priced with Ethereum's update fraction was accepted on Gnosis Chain at {timestamp}"
        );
    }
    for (timestamp, fraction) in [(1710338135, 3338477), (1746612311, 5007716)] {
        assert_eq!(forks().get_blob_base_fee_update_fraction(timestamp), fraction);
    }
}

#[test]
fn gnosis_floors_the_blob_price_at_one_gwei() {
    assert_eq!(gnosis_forks().min_blob_base_fee, 1_000_000_000);
    assert_eq!(forks().min_blob_base_fee, 1);
    let (block, mut receipts) = fixture(envelopes(false), 1746612311, 5007716, 1, true);
    let excess = block.header.excess_blob_gas.unwrap() as u128;
    receipts[3].blob_gas_price = Some(fake_exponential(1_000_000_000, excess, GNOSIS_FRACTION));
    verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &gnosis_forks()).unwrap();
    assert!(
        verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &forks()).is_err(),
        "the Gnosis price is not Ethereum's"
    );
}

#[test]
fn gnosis_rejects_the_ethereum_blob_price() {
    let (block, receipts) = fixture(envelopes(false), 1746612311, 5007716, 1, true);
    assert!(
        verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &gnosis_forks())
            .is_err(),
        "a receipt priced with a 1 wei floor was accepted on Gnosis Chain"
    );
}

#[test]
fn a_zero_blob_gas_used_matches_a_transaction_without_blobs() {
    let (block, mut receipts) = fixture(envelopes(false), 1746612311, 5007716, 1, true);
    assert_eq!(receipts[0].blob_gas_used, None);
    receipts[0].blob_gas_used = Some(0);
    verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &forks()).unwrap();
    receipts[0].blob_gas_used = Some(1);
    assert!(
        verify_authenticated_block_receipts::<Ethereum>(&receipts, &block, &forks()).is_err(),
        "a transaction without blobs was given blob gas"
    );
}

