//! Gnosis Chain: the preset, the network constants and the light client proofs, checked against
//! answers recorded from `https://rpc-gbc.gnosischain.com` on 2026-11-05 (`testdata/gnosis/`).
//! `https://gnosis-beacon-api.publicnode.com` served the same bootstrap, updates and finality
//! update byte for byte. The checkpoint is the root of the bootstrap's header.
//!
//! Every verification runs on a fixed clock, so the result does not depend on when the test runs.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use alloy::primitives::B256;
use eyre::Result;
use serde::de::DeserializeOwned;
use serde_json::Value;
use typenum::Unsigned;

use helios_consensus_core::consensus_spec::{
    ConsensusSpec, GnosisConsensusSpec, MainnetConsensusSpec,
};
use helios_consensus_core::errors::ConsensusError;
use helios_consensus_core::types::{Bootstrap, FinalityUpdate, Forks, LightClientStore, Update};
use helios_consensus_core::{
    apply_bootstrap, apply_update, expected_current_slot, verify_bootstrap, verify_finality_update,
    verify_update,
};
use helios_ethereum::config::networks::{self, Network};

type Gnosis = GnosisConsensusSpec;
type Mainnet = MainnetConsensusSpec;

/// Seconds since the epoch of the slot after the finality update's signature slot (30979381).
const NOW: u64 = 1_793_890_250;
const FINALITY_SIGNATURE_SLOT: u64 = 30_979_381;

fn fixture(name: &str) -> Value {
    let path = format!("{}/testdata/gnosis/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn parse<T: DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).unwrap()
}

fn checkpoint() -> B256 {
    parse(fixture("checkpoint.json")["data"]["root"].clone())
}

fn bootstrap_json() -> Value {
    fixture("bootstrap.json")["data"].clone()
}

fn finality_json() -> Value {
    fixture("finality.json")["data"].clone()
}

fn updates_json() -> Vec<Value> {
    fixture("updates.json")
        .as_array()
        .unwrap()
        .iter()
        .map(|update| update["data"].clone())
        .collect()
}

fn forks() -> Forks {
    networks::gnosis().forks
}

fn genesis_root() -> B256 {
    networks::gnosis().chain.genesis_root
}

/// The slot a client with the clock at `seconds` expects, using the slot time of `S`.
fn slot_at<S: ConsensusSpec>(seconds: u64) -> u64 {
    let now: SystemTime = UNIX_EPOCH + Duration::from_secs(seconds);
    expected_current_slot::<S>(now, networks::gnosis().chain.genesis_time)
}

fn store<S: ConsensusSpec>(bootstrap: &Bootstrap<S>) -> LightClientStore<S> {
    let mut store = LightClientStore::<S>::default();
    apply_bootstrap::<S>(&mut store, bootstrap);
    store
}

fn consensus_error<T>(result: Result<T>) -> ConsensusError {
    match result {
        Ok(_) => panic!("verification passed"),
        Err(err) => err
            .downcast::<ConsensusError>()
            .unwrap_or_else(|err| panic!("not a consensus error: {err}")),
    }
}

macro_rules! assert_rejected {
    ($result:expr, $kind:pat) => {{
        let err = consensus_error($result);
        assert!(matches!(err, $kind), "rejected for the wrong reason: {err}");
    }};
}

/// Replaces a hex string field of `value` along `path` with `edit(old)`.
fn edit_str(value: &mut Value, path: &[&str], edit: impl FnOnce(&str) -> String) {
    let mut node = value;
    for key in path {
        node = &mut node[*key];
    }
    let new = edit(node.as_str().unwrap());
    *node = Value::String(new);
}

/// Flips the lowest bit of the hex digit `at` characters after the `0x` prefix.
fn flip_digit(hex: &str, at: usize) -> String {
    let mut digits: Vec<u8> = hex.bytes().collect();
    let digit = &mut digits[2 + at];
    *digit = if *digit == b'0' { b'1' } else { b'0' };
    String::from_utf8(digits).unwrap()
}

#[test]
fn the_gnosis_spec_is_the_live_beacon_spec() {
    let spec = fixture("spec.json")["data"].clone();
    let value = |key: &str| spec[key].as_str().unwrap().parse::<u64>().unwrap();

    assert_eq!(spec["CONFIG_NAME"], "gnosis");
    assert_eq!(Gnosis::seconds_per_slot(), value("SECONDS_PER_SLOT"));
    assert_eq!(Gnosis::slots_per_epoch(), value("SLOTS_PER_EPOCH"));
    assert_eq!(
        Gnosis::epochs_per_sync_committee_period(),
        value("EPOCHS_PER_SYNC_COMMITTEE_PERIOD")
    );
    assert_eq!(Gnosis::sync_committee_size(), value("SYNC_COMMITTEE_SIZE"));
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxProposerSlashings::to_u64(),
        value("MAX_PROPOSER_SLASHINGS")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxAttesterSlashings::to_u64(),
        value("MAX_ATTESTER_SLASHINGS")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxAttesterSlashingsElectra::to_u64(),
        value("MAX_ATTESTER_SLASHINGS_ELECTRA")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxAttestations::to_u64(),
        value("MAX_ATTESTATIONS")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxAttestationsElectra::to_u64(),
        value("MAX_ATTESTATIONS_ELECTRA")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxCommitteesPerSlot::to_u64(),
        value("MAX_COMMITTEES_PER_SLOT")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxValidatorsPerCommittee::to_u64(),
        value("MAX_VALIDATORS_PER_COMMITTEE")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxValidatorsPerSlot::to_u64(),
        value("MAX_VALIDATORS_PER_COMMITTEE") * value("MAX_COMMITTEES_PER_SLOT")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxDeposits::to_u64(),
        value("MAX_DEPOSITS")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxVoluntaryExits::to_u64(),
        value("MAX_VOLUNTARY_EXITS")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxBlsToExecutionChanged::to_u64(),
        value("MAX_BLS_TO_EXECUTION_CHANGES")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxBlobKzgCommitments::to_u64(),
        value("MAX_BLOB_COMMITMENTS_PER_BLOCK")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxWithdrawals::to_u64(),
        value("MAX_WITHDRAWALS_PER_PAYLOAD")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxDepositRequests::to_u64(),
        value("MAX_DEPOSIT_REQUESTS_PER_PAYLOAD")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxWithdrawalRequests::to_u64(),
        value("MAX_WITHDRAWAL_REQUESTS_PER_PAYLOAD")
    );
    assert_eq!(
        <Gnosis as ConsensusSpec>::MaxConsolidationRequests::to_u64(),
        value("MAX_CONSOLIDATION_REQUESTS_PER_PAYLOAD")
    );
}

#[test]
fn the_mainnet_preset_is_not_the_gnosis_preset() {
    let spec = fixture("spec.json")["data"].clone();
    let value = |key: &str| spec[key].as_str().unwrap().parse::<u64>().unwrap();

    assert_ne!(Mainnet::seconds_per_slot(), value("SECONDS_PER_SLOT"));
    assert_ne!(Mainnet::slots_per_epoch(), value("SLOTS_PER_EPOCH"));
    assert_ne!(
        Mainnet::epochs_per_sync_committee_period(),
        value("EPOCHS_PER_SYNC_COMMITTEE_PERIOD")
    );
    assert_ne!(
        <Mainnet as ConsensusSpec>::MaxWithdrawals::to_u64(),
        value("MAX_WITHDRAWALS_PER_PAYLOAD")
    );
}

#[test]
fn the_gnosis_network_is_the_live_beacon_network() {
    let config = networks::gnosis();
    let spec = fixture("spec.json")["data"].clone();
    let genesis = fixture("genesis.json")["data"].clone();

    assert_eq!(
        config.chain.genesis_time.to_string(),
        genesis["genesis_time"].as_str().unwrap()
    );
    assert_eq!(
        format!("{:#x}", config.chain.genesis_root),
        genesis["genesis_validators_root"].as_str().unwrap()
    );
    assert_eq!(
        format!("{:#x}", config.forks.genesis.fork_version),
        genesis["genesis_fork_version"].as_str().unwrap()
    );

    for (name, fork) in [
        ("ALTAIR", &config.forks.altair),
        ("BELLATRIX", &config.forks.bellatrix),
        ("CAPELLA", &config.forks.capella),
        ("DENEB", &config.forks.deneb),
        ("ELECTRA", &config.forks.electra),
        ("FULU", &config.forks.fulu),
        ("GLOAS", &config.forks.gloas),
    ] {
        assert_eq!(
            fork.epoch.to_string(),
            spec[format!("{name}_FORK_EPOCH")].as_str().unwrap(),
            "{name} epoch"
        );
        assert_eq!(
            format!("{:#x}", fork.fork_version),
            spec[format!("{name}_FORK_VERSION")].as_str().unwrap(),
            "{name} version"
        );
    }

    let schedule = fixture("fork_schedule.json")["data"].clone();
    let scheduled: Vec<(String, String)> = schedule
        .as_array()
        .unwrap()
        .iter()
        .map(|fork| {
            (
                fork["epoch"].as_str().unwrap().to_string(),
                fork["current_version"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    let configured: Vec<(String, String)> = [
        &config.forks.genesis,
        &config.forks.altair,
        &config.forks.bellatrix,
        &config.forks.capella,
        &config.forks.deneb,
        &config.forks.electra,
        &config.forks.fulu,
    ]
    .iter()
    .map(|fork| (fork.epoch.to_string(), format!("{:#x}", fork.fork_version)))
    .collect();
    assert_eq!(configured, scheduled);

    assert_eq!(config.chain.chain_id, 100);
    assert_eq!(Network::from_chain_id(100).unwrap(), Network::Gnosis);
}

#[test]
fn a_signed_execution_header_confirms_the_slot_time_and_genesis() {
    let finality: FinalityUpdate<Gnosis> = parse(finality_json());
    let attested = finality.attested_header();
    let slot = attested.beacon().slot;
    let timestamp = *attested.execution().unwrap().timestamp();

    let genesis_time = networks::gnosis().chain.genesis_time;
    assert_eq!(timestamp, genesis_time + slot * Gnosis::seconds_per_slot());
    assert_ne!(timestamp, genesis_time + slot * Mainnet::seconds_per_slot());
}

#[test]
fn the_clock_counts_five_second_slots() {
    assert_eq!(slot_at::<Gnosis>(NOW), FINALITY_SIGNATURE_SLOT + 1);
    // Helios 0.12.0 counted 12 second slots whatever the network.
    assert_eq!(
        slot_at::<Mainnet>(NOW),
        (NOW - networks::gnosis().chain.genesis_time) / 12
    );
}

#[test]
fn the_recorded_bootstrap_verifies() {
    let bootstrap: Bootstrap<Gnosis> = parse(bootstrap_json());
    verify_bootstrap::<Gnosis>(&bootstrap, checkpoint(), &forks()).unwrap();
    assert_eq!(bootstrap.header().beacon().slot, 30_979_328);
}

#[test]
fn the_recorded_updates_verify() {
    let bootstrap: Bootstrap<Gnosis> = parse(bootstrap_json());
    let updates: Vec<Update<Gnosis>> = updates_json().into_iter().map(parse).collect();
    assert_eq!(updates.len(), 2);
    let clock = slot_at::<Gnosis>(NOW);

    // Two answers recorded apart agree: the older update carries, as the committee of the next
    // period, the committee the bootstrap holds as its current one.
    assert_eq!(
        updates[0].next_sync_committee(),
        bootstrap.current_sync_committee()
    );

    let mut store = store(&bootstrap);
    verify_update::<Gnosis>(&updates[1], clock, &store, genesis_root(), &forks()).unwrap();
    apply_update::<Gnosis>(&mut store, &updates[1]);
    assert_eq!(
        store.next_sync_committee.as_ref().unwrap(),
        updates[1].next_sync_committee()
    );

    // The older update is signed by the committee of the period before the bootstrap's.
    let fresh = self::store(&bootstrap);
    assert_rejected!(
        verify_update::<Gnosis>(&updates[0], clock, &fresh, genesis_root(), &forks()),
        ConsensusError::InvalidPeriod
    );
}

#[test]
fn the_recorded_finality_update_verifies() {
    let bootstrap: Bootstrap<Gnosis> = parse(bootstrap_json());
    let finality: FinalityUpdate<Gnosis> = parse(finality_json());
    assert_eq!(*finality.signature_slot(), FINALITY_SIGNATURE_SLOT);

    let store = store(&bootstrap);
    verify_finality_update::<Gnosis>(
        &finality,
        slot_at::<Gnosis>(NOW),
        &store,
        genesis_root(),
        &forks(),
    )
    .unwrap();
}

fn verify_finality(json: Value) -> Result<()> {
    let bootstrap: Bootstrap<Gnosis> = parse(bootstrap_json());
    let finality: FinalityUpdate<Gnosis> = parse(json);
    verify_finality_update::<Gnosis>(
        &finality,
        slot_at::<Gnosis>(NOW),
        &store(&bootstrap),
        genesis_root(),
        &forks(),
    )
}

#[test]
fn a_tampered_signature_is_rejected() {
    let mut json = finality_json();
    edit_str(
        &mut json,
        &["sync_aggregate", "sync_committee_signature"],
        |s| flip_digit(s, 40),
    );
    assert_rejected!(verify_finality(json), ConsensusError::InvalidSignature);
}

#[test]
fn a_valid_signature_over_other_data_is_rejected() {
    // A signature that decodes to a point of the right group, made by the same committee over a
    // different header: only the pairing check can refuse it.
    let other = updates_json()[1]["sync_aggregate"]["sync_committee_signature"].clone();
    let mut json = finality_json();
    json["sync_aggregate"]["sync_committee_signature"] = other;
    assert_rejected!(verify_finality(json), ConsensusError::InvalidSignature);
}

#[test]
fn a_changed_participant_set_is_rejected() {
    // The first participant that signed is marked as absent.
    let mut json = finality_json();
    edit_str(
        &mut json,
        &["sync_aggregate", "sync_committee_bits"],
        |bits| {
            let mut bytes = alloy::hex::decode(bits).unwrap();
            let first = bytes.iter().position(|byte| *byte != 0).unwrap();
            bytes[first] &= bytes[first] - 1;
            format!("0x{}", alloy::hex::encode(bytes))
        },
    );
    assert_rejected!(verify_finality(json), ConsensusError::InvalidSignature);
}

#[test]
fn no_participant_is_rejected() {
    let mut json = finality_json();
    edit_str(
        &mut json,
        &["sync_aggregate", "sync_committee_bits"],
        |bits| format!("0x{}", "00".repeat((bits.len() - 2) / 2)),
    );
    assert_rejected!(
        verify_finality(json),
        ConsensusError::InsufficientParticipation
    );
}

#[test]
fn a_tampered_attested_header_is_rejected() {
    // The signature covers the attested header: a changed proposer index fails it, a changed
    // state root also breaks the finality proof that hangs from it.
    let mut json = finality_json();
    edit_str(
        &mut json,
        &["attested_header", "beacon", "proposer_index"],
        |_| "12345".to_string(),
    );
    assert_rejected!(verify_finality(json), ConsensusError::InvalidSignature);

    let mut json = finality_json();
    edit_str(
        &mut json,
        &["attested_header", "beacon", "state_root"],
        |root| flip_digit(root, 10),
    );
    assert_rejected!(verify_finality(json), ConsensusError::InvalidFinalityProof);
}

#[test]
fn a_tampered_finalized_header_is_rejected() {
    let mut json = finality_json();
    edit_str(
        &mut json,
        &["finalized_header", "beacon", "state_root"],
        |root| flip_digit(root, 10),
    );
    assert_rejected!(verify_finality(json), ConsensusError::InvalidFinalityProof);
}

#[test]
fn a_tampered_execution_payload_is_rejected() {
    // The execution state root is what every balance and code proof is checked against.
    let mut json = finality_json();
    edit_str(
        &mut json,
        &["attested_header", "execution", "state_root"],
        |root| flip_digit(root, 10),
    );
    assert_rejected!(
        verify_finality(json),
        ConsensusError::InvalidExecutionPayloadProof
    );
}

#[test]
fn a_tampered_finality_branch_is_rejected() {
    let mut json = finality_json();
    json["finality_branch"][0] =
        Value::String(flip_digit(json["finality_branch"][0].as_str().unwrap(), 3));
    assert_rejected!(verify_finality(json), ConsensusError::InvalidFinalityProof);
}

#[test]
fn a_wrong_genesis_root_is_rejected() {
    let bootstrap: Bootstrap<Gnosis> = parse(bootstrap_json());
    let finality: FinalityUpdate<Gnosis> = parse(finality_json());
    let ethereum_root = networks::mainnet().chain.genesis_root;
    for root in [B256::ZERO, ethereum_root] {
        assert_rejected!(
            verify_finality_update::<Gnosis>(
                &finality,
                slot_at::<Gnosis>(NOW),
                &store(&bootstrap),
                root,
                &forks(),
            ),
            ConsensusError::InvalidSignature
        );
    }
}

#[test]
fn another_networks_fork_versions_are_rejected() {
    let bootstrap: Bootstrap<Gnosis> = parse(bootstrap_json());
    let finality: FinalityUpdate<Gnosis> = parse(finality_json());
    let verify = |forks: &Forks| {
        verify_finality_update::<Gnosis>(
            &finality,
            slot_at::<Gnosis>(NOW),
            &store(&bootstrap),
            genesis_root(),
            forks,
        )
    };
    // Mainnet's fork versions sign a different domain.
    assert_rejected!(
        verify(&networks::mainnet().forks),
        ConsensusError::InvalidSignature
    );
    // Sepolia's schedule has Gloas active at an epoch Gnosis is past, so the headers are read
    // as a fork they are not.
    assert_rejected!(
        verify(&networks::sepolia().forks),
        ConsensusError::InvalidExecutionPayloadProof
    );
}

#[test]
fn a_clock_behind_the_signature_slot_is_rejected() {
    let bootstrap: Bootstrap<Gnosis> = parse(bootstrap_json());
    let finality: FinalityUpdate<Gnosis> = parse(finality_json());
    let clock = slot_at::<Gnosis>(NOW - 10);
    assert!(clock < FINALITY_SIGNATURE_SLOT);
    assert_rejected!(
        verify_finality_update::<Gnosis>(
            &finality,
            clock,
            &store(&bootstrap),
            genesis_root(),
            &forks()
        ),
        ConsensusError::InvalidTimestamp
    );
}

#[test]
fn a_twelve_second_clock_is_rejected() {
    // With 12 second slots, as Helios 0.12.0 computed them for every network, the clock runs
    // 2.4 times slow and every fresh update lies in its future.
    let bootstrap: Bootstrap<Gnosis> = parse(bootstrap_json());
    let finality: FinalityUpdate<Gnosis> = parse(finality_json());
    let slow = slot_at::<Mainnet>(NOW);
    assert_rejected!(
        verify_finality_update::<Gnosis>(
            &finality,
            slow,
            &store(&bootstrap),
            genesis_root(),
            &forks()
        ),
        ConsensusError::InvalidTimestamp
    );
}

#[test]
fn the_mainnet_spec_rejects_the_bootstrap() {
    // The same recorded answer read with the mainnet preset: 32 slots per epoch put the header in
    // the wrong epoch, so the committee proof is checked at the wrong depth.
    let bootstrap: Bootstrap<Mainnet> = parse(bootstrap_json());
    assert_rejected!(
        verify_bootstrap::<Mainnet>(&bootstrap, checkpoint(), &forks()),
        ConsensusError::InvalidCurrentSyncCommitteeProof
    );
}

#[test]
fn the_mainnet_spec_rejects_the_finality_update_from_a_trusted_store() {
    // A store built from the bootstrap without verifying it, so that the update is what is tested.
    let bootstrap: Bootstrap<Mainnet> = parse(bootstrap_json());
    let finality: FinalityUpdate<Mainnet> = parse(finality_json());
    assert_rejected!(
        verify_finality_update::<Mainnet>(
            &finality,
            slot_at::<Gnosis>(NOW),
            &store(&bootstrap),
            genesis_root(),
            &forks(),
        ),
        ConsensusError::InvalidFinalityProof
    );
}

#[test]
fn a_tampered_bootstrap_is_rejected() {
    let bootstrap = |json: Value| -> Result<()> {
        let bootstrap: Bootstrap<Gnosis> = parse(json);
        verify_bootstrap::<Gnosis>(&bootstrap, checkpoint(), &forks())
    };

    let mut json = bootstrap_json();
    edit_str(&mut json, &["header", "beacon", "proposer_index"], |_| {
        "1".to_string()
    });
    assert_rejected!(bootstrap(json), ConsensusError::InvalidHeaderHash(..));

    let mut json = bootstrap_json();
    json["current_sync_committee"]["pubkeys"][7] = Value::String(flip_digit(
        json["current_sync_committee"]["pubkeys"][7]
            .as_str()
            .unwrap(),
        20,
    ));
    assert_rejected!(
        bootstrap(json),
        ConsensusError::InvalidCurrentSyncCommitteeProof
    );

    let mut json = bootstrap_json();
    edit_str(
        &mut json,
        &["current_sync_committee", "aggregate_pubkey"],
        |key| flip_digit(key, 20),
    );
    assert_rejected!(
        bootstrap(json),
        ConsensusError::InvalidCurrentSyncCommitteeProof
    );

    let mut json = bootstrap_json();
    json["current_sync_committee_branch"][2] = Value::String(flip_digit(
        json["current_sync_committee_branch"][2].as_str().unwrap(),
        3,
    ));
    assert_rejected!(
        bootstrap(json),
        ConsensusError::InvalidCurrentSyncCommitteeProof
    );
}

#[test]
fn a_wrong_checkpoint_is_rejected() {
    let bootstrap: Bootstrap<Gnosis> = parse(bootstrap_json());
    let mut wrong = checkpoint();
    wrong.0[0] ^= 1;
    for root in [wrong, B256::ZERO] {
        assert_rejected!(
            verify_bootstrap::<Gnosis>(&bootstrap, root, &forks()),
            ConsensusError::InvalidHeaderHash(..)
        );
    }
}

#[test]
fn a_tampered_update_is_rejected() {
    let clock = slot_at::<Gnosis>(NOW);
    let bootstrap: Bootstrap<Gnosis> = parse(bootstrap_json());
    let verify = |json: Value| -> Result<()> {
        let update: Update<Gnosis> = parse(json);
        verify_update::<Gnosis>(&update, clock, &store(&bootstrap), genesis_root(), &forks())
    };
    let update = || updates_json()[1].clone();
    verify(update()).unwrap();

    let mut json = update();
    json["next_sync_committee"]["pubkeys"][3] = Value::String(flip_digit(
        json["next_sync_committee"]["pubkeys"][3].as_str().unwrap(),
        20,
    ));
    assert_rejected!(verify(json), ConsensusError::InvalidNextSyncCommitteeProof);

    let mut json = update();
    json["next_sync_committee_branch"][1] = Value::String(flip_digit(
        json["next_sync_committee_branch"][1].as_str().unwrap(),
        3,
    ));
    assert_rejected!(verify(json), ConsensusError::InvalidNextSyncCommitteeProof);

    let mut json = update();
    edit_str(
        &mut json,
        &["sync_aggregate", "sync_committee_signature"],
        |s| flip_digit(s, 40),
    );
    assert_rejected!(verify(json), ConsensusError::InvalidSignature);

    let mut json = update();
    edit_str(
        &mut json,
        &["finalized_header", "beacon", "state_root"],
        |root| flip_digit(root, 10),
    );
    assert_rejected!(verify(json), ConsensusError::InvalidFinalityProof);
}
