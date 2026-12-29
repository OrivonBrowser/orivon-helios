use std::fmt::Display;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
use std::str::FromStr;

use alloy::primitives::{b256, fixed_bytes};
#[cfg(not(target_arch = "wasm32"))]
use dirs::home_dir;
use eyre::Result;
use serde::{Deserialize, Serialize};
use strum::EnumIter;
use url::Url;

use helios_common::fork_schedule::{BlobFeeFractions, ForkSchedule};
use helios_consensus_core::types::{Fork, Forks};

use crate::config::base::BaseConfig;
use crate::config::types::ChainConfig;

#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, EnumIter, Hash, Eq, PartialEq, PartialOrd, Ord,
)]
pub enum Network {
    Mainnet,
    Sepolia,
    Hoodi,
    Plataberget,
    Gnosis,
}

impl FromStr for Network {
    type Err = eyre::Report;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "mainnet" => Ok(Self::Mainnet),
            "sepolia" => Ok(Self::Sepolia),
            "hoodi" => Ok(Self::Hoodi),
            "plataberget" => Ok(Self::Plataberget),
            "gnosis" => Ok(Self::Gnosis),
            _ => Err(eyre::eyre!("network not recognized")),
        }
    }
}

impl Display for Network {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Self::Mainnet => "mainnet",
            Self::Sepolia => "sepolia",
            Self::Hoodi => "hoodi",
            Self::Plataberget => "plataberget",
            Self::Gnosis => "gnosis",
        };

        f.write_str(str)
    }
}

impl Network {
    pub fn to_base_config(&self) -> BaseConfig {
        match self {
            Self::Mainnet => mainnet(),
            Self::Sepolia => sepolia(),
            Self::Hoodi => hoodi(),
            Self::Plataberget => plataberget(),
            Self::Gnosis => gnosis(),
        }
    }

    pub fn from_chain_id(id: u64) -> Result<Self> {
        match id {
            1 => Ok(Network::Mainnet),
            11155111 => Ok(Network::Sepolia),
            560048 => Ok(Network::Hoodi),
            7091047534 => Ok(Network::Plataberget),
            100 => Ok(Network::Gnosis),
            _ => Err(eyre::eyre!("chain id not known")),
        }
    }
}

pub fn mainnet() -> BaseConfig {
    BaseConfig {
        default_checkpoint: b256!(
            "9b41a80f58c52068a00e8535b8d6704769c7577a5fd506af5e0c018687991d55"
        ),
        rpc_port: 8545,
        consensus_rpc: Some(Url::parse("https://ethereum.operationsolarstorm.org").unwrap()),
        chain: ChainConfig {
            chain_id: 1,
            genesis_time: 1606824023,
            genesis_root: b256!("4b363db94e286120d76eb905340fdd4e54bfe9f06bf33ff6cf5ad27f511bfe95"),
        },
        forks: Forks {
            genesis: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("00000000"),
            },
            altair: Fork {
                epoch: 74240,
                fork_version: fixed_bytes!("01000000"),
            },
            bellatrix: Fork {
                epoch: 144896,
                fork_version: fixed_bytes!("02000000"),
            },
            capella: Fork {
                epoch: 194048,
                fork_version: fixed_bytes!("03000000"),
            },
            deneb: Fork {
                epoch: 269568,
                fork_version: fixed_bytes!("04000000"),
            },
            electra: Fork {
                epoch: 364032,
                fork_version: fixed_bytes!("05000000"),
            },
            fulu: Fork {
                epoch: 411392,
                fork_version: fixed_bytes!("06000000"),
            },
            gloas: Fork {
                epoch: u64::MAX,
                fork_version: fixed_bytes!("07000000"),
            },
        },
        execution_forks: EthereumForkSchedule::mainnet(),
        max_checkpoint_age: 1_209_600, // 14 days
        #[cfg(not(target_arch = "wasm32"))]
        data_dir: Some(data_dir(Network::Mainnet)),
        ..std::default::Default::default()
    }
}

pub fn sepolia() -> BaseConfig {
    BaseConfig {
        default_checkpoint: b256!(
            "4065c2509eaa15dbe60e1f80cff5205a532aa95aaa1d73c1c286f7f8535555d4"
        ),
        rpc_port: 8545,
        consensus_rpc: None,
        chain: ChainConfig {
            chain_id: 11155111,
            genesis_time: 1655733600,
            genesis_root: b256!("d8ea171f3c94aea21ebc42a1ed61052acf3f9209c00e4efbaaddac09ed9b8078"),
        },
        forks: Forks {
            genesis: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("90000069"),
            },
            altair: Fork {
                epoch: 50,
                fork_version: fixed_bytes!("90000070"),
            },
            bellatrix: Fork {
                epoch: 100,
                fork_version: fixed_bytes!("90000071"),
            },
            capella: Fork {
                epoch: 56832,
                fork_version: fixed_bytes!("90000072"),
            },
            deneb: Fork {
                epoch: 132608,
                fork_version: fixed_bytes!("90000073"),
            },
            electra: Fork {
                epoch: 222464,
                fork_version: fixed_bytes!("90000074"),
            },
            fulu: Fork {
                epoch: 272640,
                fork_version: fixed_bytes!("90000075"),
            },
            gloas: Fork {
                epoch: 353024,
                fork_version: fixed_bytes!("90000076"),
            },
        },
        execution_forks: EthereumForkSchedule::sepolia(),
        max_checkpoint_age: 1_209_600, // 14 days
        #[cfg(not(target_arch = "wasm32"))]
        data_dir: Some(data_dir(Network::Sepolia)),
        ..std::default::Default::default()
    }
}

pub fn hoodi() -> BaseConfig {
    BaseConfig {
        default_checkpoint: b256!(
            "3335028555f5fff431f82f978d2503ed59bc8da00a86217eea9befa9d486a049"
        ),
        rpc_port: 8545,
        consensus_rpc: None,
        chain: ChainConfig {
            chain_id: 560048,
            genesis_time: 1742213400,
            genesis_root: b256!("212f13fc4df078b6cb7db228f1c8307566dcecf900867401a92023d7ba99cb5f"),
        },
        forks: Forks {
            genesis: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("10000910"),
            },
            altair: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("20000910"),
            },
            bellatrix: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("30000910"),
            },
            capella: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("40000910"),
            },
            deneb: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("50000910"),
            },
            electra: Fork {
                epoch: 2048,
                fork_version: fixed_bytes!("60000910"),
            },
            fulu: Fork {
                epoch: 50688,
                fork_version: fixed_bytes!("70000910"),
            },
            gloas: Fork {
                epoch: u64::MAX,
                fork_version: fixed_bytes!("80000910"),
            },
        },
        execution_forks: EthereumForkSchedule::hoodi(),
        max_checkpoint_age: 1_209_600, // 14 days
        #[cfg(not(target_arch = "wasm32"))]
        data_dir: Some(data_dir(Network::Hoodi)),
        ..std::default::Default::default()
    }
}

pub fn plataberget() -> BaseConfig {
    BaseConfig {
        default_checkpoint: b256!(
            "b6f4e50f573bc4094cd1cbb74a4adca6653cd6e74da5a7f0b82824715a8415d0"
        ),
        rpc_port: 8545,
        consensus_rpc: Some(
            Url::parse("https://beacon.plataberget.ethpandaops.io/nimbus").unwrap(),
        ),
        // Route to Geth for eth_getProof support at recent block hashes.
        execution_rpc: Some(
            Url::parse("https://rpc.plataberget.ethpandaops.io/?use-upstream=*geth*").unwrap(),
        ),
        chain: ChainConfig {
            chain_id: 7091047534,
            genesis_time: 1786622400,
            genesis_root: b256!("bb4a1a9e3f7f4e10edcd734e4acc3b5ffd4f830efe0af2748fa458cfee5d2658"),
        },
        forks: Forks {
            genesis: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("10733183"),
            },
            altair: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("20733183"),
            },
            bellatrix: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("30733183"),
            },
            capella: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("40733183"),
            },
            deneb: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("50733183"),
            },
            electra: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("60733183"),
            },
            fulu: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("70733183"),
            },
            gloas: Fork {
                epoch: 1536,
                fork_version: fixed_bytes!("80733183"),
            },
        },
        execution_forks: EthereumForkSchedule::plataberget(),
        max_checkpoint_age: 1_209_600, // 14 days
        #[cfg(not(target_arch = "wasm32"))]
        data_dir: Some(data_dir(Network::Plataberget)),
        ..std::default::Default::default()
    }
}

/// Gnosis Chain. The genesis root, fork versions and fork epochs are the values a Gnosis beacon
/// node serves at `/eth/v1/beacon/genesis` and `/eth/v1/config/fork_schedule`. No checkpoint is
/// built in: the weak subjectivity period on this chain is about ten hours, so any root shipped
/// with a release is already too old to trust, and the caller supplies a recent one.
pub fn gnosis() -> BaseConfig {
    BaseConfig {
        rpc_port: 8545,
        consensus_rpc: None,
        chain: ChainConfig {
            chain_id: 100,
            genesis_time: 1638993340,
            genesis_root: b256!("f5dcb5564e829aab27264b9becd5dfaa017085611224cb3036f573368dbb9d47"),
        },
        forks: Forks {
            genesis: Fork {
                epoch: 0,
                fork_version: fixed_bytes!("00000064"),
            },
            altair: Fork {
                epoch: 512,
                fork_version: fixed_bytes!("01000064"),
            },
            bellatrix: Fork {
                epoch: 385536,
                fork_version: fixed_bytes!("02000064"),
            },
            capella: Fork {
                epoch: 648704,
                fork_version: fixed_bytes!("03000064"),
            },
            deneb: Fork {
                epoch: 889856,
                fork_version: fixed_bytes!("04000064"),
            },
            electra: Fork {
                epoch: 1337856,
                fork_version: fixed_bytes!("05000064"),
            },
            fulu: Fork {
                epoch: 1714688,
                fork_version: fixed_bytes!("06000064"),
            },
            gloas: Fork {
                epoch: u64::MAX,
                fork_version: fixed_bytes!("07000064"),
            },
        },
        execution_forks: EthereumForkSchedule::gnosis(),
        max_checkpoint_age: 36_000, // 10 hours
        strict_checkpoint_age: true,
        #[cfg(not(target_arch = "wasm32"))]
        data_dir: Some(data_dir(Network::Gnosis)),
        ..std::default::Default::default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn data_dir(network: Network) -> PathBuf {
    match home_dir() {
        Some(home) => home.join(format!(".helios/data/{network}")),
        None => std::env::temp_dir().join(format!("helios/data/{network}")),
    }
}

pub struct EthereumForkSchedule;

impl EthereumForkSchedule {
    fn mainnet() -> ForkSchedule {
        ForkSchedule {
            frontier_timestamp: 1438226773,
            homestead_timestamp: 1457938193,
            dao_timestamp: 1468977640,
            tangerine_timestamp: 1476753571,
            spurious_dragon_timestamp: 1479788144,
            byzantium_timestamp: 1508131331,
            constantinople_timestamp: 1551340324,
            petersburg_timestamp: 1551340324,
            istanbul_timestamp: 1575807909,
            muir_glacier_timestamp: 1577953849,
            berlin_timestamp: 1618481223,
            london_timestamp: 1628166822,
            arrow_glacier_timestamp: 1639036523,
            gray_glacier_timestamp: 1656586444,
            paris_timestamp: 1663224162,
            shanghai_timestamp: 1681338455,
            cancun_timestamp: 1710338135,
            prague_timestamp: 1746612311,
            osaka_timestamp: 1764798551,
            // Mainnet BPO schedule: EIP-8134 and EIP-8135.
            bpo1_timestamp: 1765290071,
            bpo2_timestamp: 1767747671,
            amsterdam_timestamp: u64::MAX,

            ..Default::default()
        }
    }

    fn sepolia() -> ForkSchedule {
        ForkSchedule {
            frontier_timestamp: 1633267481,
            homestead_timestamp: 1633267481,
            dao_timestamp: 1633267481,
            tangerine_timestamp: 1633267481,
            spurious_dragon_timestamp: 1633267481,
            byzantium_timestamp: 1633267481,
            constantinople_timestamp: 1633267481,
            petersburg_timestamp: 1633267481,
            istanbul_timestamp: 1633267481,
            muir_glacier_timestamp: 1633267481,
            berlin_timestamp: 1633267481,
            london_timestamp: 1633267481,
            arrow_glacier_timestamp: 1633267481,
            gray_glacier_timestamp: 1633267481,
            paris_timestamp: 1633267481,
            shanghai_timestamp: 1677557088,
            cancun_timestamp: 1706655072,
            prague_timestamp: 1741159776,
            osaka_timestamp: 1760427360,
            bpo1_timestamp: 1761017184,
            bpo2_timestamp: 1761607008,
            amsterdam_timestamp: 1791294816,

            ..Default::default()
        }
    }

    fn hoodi() -> ForkSchedule {
        ForkSchedule {
            frontier_timestamp: 0,
            homestead_timestamp: 0,
            dao_timestamp: 0,
            tangerine_timestamp: 0,
            spurious_dragon_timestamp: 0,
            byzantium_timestamp: 0,
            constantinople_timestamp: 0,
            petersburg_timestamp: 0,
            istanbul_timestamp: 0,
            muir_glacier_timestamp: 0,
            berlin_timestamp: 0,
            london_timestamp: 0,
            arrow_glacier_timestamp: 0,
            gray_glacier_timestamp: 0,
            paris_timestamp: 0,
            shanghai_timestamp: 0,
            cancun_timestamp: 0,
            prague_timestamp: 1742999832,
            osaka_timestamp: 1761677592,
            bpo1_timestamp: 1762365720,
            bpo2_timestamp: 1762955544,
            amsterdam_timestamp: u64::MAX,

            ..Default::default()
        }
    }

    fn plataberget() -> ForkSchedule {
        ForkSchedule {
            frontier_timestamp: 0,
            homestead_timestamp: 0,
            dao_timestamp: 0,
            tangerine_timestamp: 0,
            spurious_dragon_timestamp: 0,
            byzantium_timestamp: 0,
            constantinople_timestamp: 0,
            petersburg_timestamp: 0,
            istanbul_timestamp: 0,
            muir_glacier_timestamp: 0,
            berlin_timestamp: 0,
            london_timestamp: 0,
            arrow_glacier_timestamp: 0,
            gray_glacier_timestamp: 0,
            paris_timestamp: 0,
            shanghai_timestamp: 0,
            cancun_timestamp: 0,
            prague_timestamp: 0,
            osaka_timestamp: 0,
            bpo1_timestamp: 0,
            bpo2_timestamp: 0,
            amsterdam_timestamp: 1787212224,

            ..Default::default()
        }
    }

    /// The timestamps are `genesis_time + epoch * 16 * 5` for the consensus fork of the same
    /// name. The execution forks before Shanghai are left at 0: this client only ever proves
    /// blocks from the last few hours, all of them after the merge.
    fn gnosis() -> ForkSchedule {
        ForkSchedule {
            frontier_timestamp: 0,
            homestead_timestamp: 0,
            dao_timestamp: 0,
            tangerine_timestamp: 0,
            spurious_dragon_timestamp: 0,
            byzantium_timestamp: 0,
            constantinople_timestamp: 0,
            petersburg_timestamp: 0,
            istanbul_timestamp: 0,
            muir_glacier_timestamp: 0,
            berlin_timestamp: 0,
            london_timestamp: 0,
            arrow_glacier_timestamp: 0,
            gray_glacier_timestamp: 0,
            paris_timestamp: 0,
            shanghai_timestamp: 1690889660,
            cancun_timestamp: 1710181820,
            prague_timestamp: 1746021820,
            osaka_timestamp: 1776168380,
            bpo1_timestamp: u64::MAX,
            bpo2_timestamp: u64::MAX,
            amsterdam_timestamp: u64::MAX,
            // Gnosis Chain's blob base fee never falls below 1 gwei, and follows the excess blob gas by an update fraction of its own (target 1 blob, maximum 2),
            // the same in Cancun and in Prague, whose EIP-7691 it keeps at its Cancun values. No blob-parameter-only fork is scheduled, so the BPO timestamps stay at the maximum.
            // Sources: the `blobSchedule` of Nethermind's `gnosis.json` and `network-upgrades/dencun.md` and `pectra.md` of gnosischain/specs.
            min_blob_base_fee: 1_000_000_000,
            blob_fee_fractions: BlobFeeFractions {
                cancun: 1_112_826,
                prague: 1_112_826,
                ..BlobFeeFractions::default()
            },

            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glamsterdam_network_forks_match_consensus_and_execution() {
        for (network, chain_id, epoch, timestamp) in [
            (Network::Plataberget, 7_091_047_534, 1536, 1_787_212_224),
            (Network::Sepolia, 11_155_111, 353024, 1_791_294_816),
        ] {
            let config = network.to_base_config();
            assert_eq!(Network::from_chain_id(chain_id).unwrap(), network);
            assert_eq!(config.forks.gloas.epoch, epoch);
            assert_eq!(config.chain.genesis_time + epoch * 32 * 12, timestamp);
            assert_eq!(config.execution_forks.amsterdam_timestamp, timestamp);
            assert_eq!(
                config
                    .execution_forks
                    .get_blob_base_fee_update_fraction(timestamp),
                11_684_671
            );
        }
    }

    #[test]
    fn gnosis_execution_forks_follow_the_consensus_epochs() {
        let config = Network::Gnosis.to_base_config();
        let timestamp_of = |epoch: u64| config.chain.genesis_time + epoch * 16 * 5;

        assert_eq!(config.chain.chain_id, 100);
        assert_eq!(
            config.execution_forks.shanghai_timestamp,
            timestamp_of(config.forks.capella.epoch)
        );
        assert_eq!(
            config.execution_forks.cancun_timestamp,
            timestamp_of(config.forks.deneb.epoch)
        );
        assert_eq!(
            config.execution_forks.prague_timestamp,
            timestamp_of(config.forks.electra.epoch)
        );
        assert_eq!(
            config.execution_forks.osaka_timestamp,
            timestamp_of(config.forks.fulu.epoch)
        );
        assert_eq!(config.forks.gloas.epoch, u64::MAX);
    }

    #[test]
    fn gnosis_is_named_and_found_by_chain_id() {
        assert_eq!("gnosis".parse::<Network>().unwrap(), Network::Gnosis);
        assert_eq!(Network::Gnosis.to_string(), "gnosis");
        assert_eq!(Network::from_chain_id(100).unwrap(), Network::Gnosis);
    }

    #[test]
    fn gnosis_has_no_built_in_checkpoint_and_a_ten_hour_age_limit() {
        let config = Network::Gnosis.to_base_config();
        assert_eq!(config.default_checkpoint, alloy::primitives::B256::ZERO);
        assert_eq!(config.max_checkpoint_age, 36_000);
        assert!(config.strict_checkpoint_age);
        assert!(config.consensus_rpc.is_none());
    }

    #[test]
    fn the_other_networks_keep_their_chain_ids() {
        for (network, chain_id) in [
            (Network::Mainnet, 1),
            (Network::Sepolia, 11_155_111),
            (Network::Hoodi, 560_048),
            (Network::Plataberget, 7_091_047_534),
        ] {
            assert_eq!(network.to_base_config().chain.chain_id, chain_id);
            assert_eq!(Network::from_chain_id(chain_id).unwrap(), network);
        }
    }
}
