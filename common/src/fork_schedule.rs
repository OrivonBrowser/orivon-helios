use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct ForkSchedule {
    // Ethereum Forks
    pub frontier_timestamp: u64,
    pub homestead_timestamp: u64,
    pub dao_timestamp: u64,
    pub tangerine_timestamp: u64,
    pub spurious_dragon_timestamp: u64,
    pub byzantium_timestamp: u64,
    pub constantinople_timestamp: u64, // Overridden by Petersburg
    pub petersburg_timestamp: u64,
    pub istanbul_timestamp: u64,
    pub muir_glacier_timestamp: u64,
    pub berlin_timestamp: u64,
    pub london_timestamp: u64,
    pub arrow_glacier_timestamp: u64,
    pub gray_glacier_timestamp: u64,
    pub paris_timestamp: u64, // Represents Merge
    pub shanghai_timestamp: u64,
    pub cancun_timestamp: u64,
    pub prague_timestamp: u64,
    pub osaka_timestamp: u64,
    pub bpo1_timestamp: u64,
    pub bpo2_timestamp: u64,
    pub amsterdam_timestamp: u64,

    // Optimism Forks
    pub bedrock_timestamp: u64,
    pub regolith_timestamp: u64,
    pub canyon_timestamp: u64,
    pub delta_timestamp: u64,
    pub ecotone_timestamp: u64,
    pub fjord_timestamp: u64,
    pub granite_timestamp: u64,
    pub holocene_timestamp: u64,
    pub isthmus_timestamp: u64,
    pub jovian_timestamp: u64,

    /// The price of one unit of blob gas when no blob gas is in excess: the `MIN_BASE_FEE_PER_BLOB_GAS` of the chain, 1 wei on Ethereum and 1 gwei on Gnosis Chain.
    #[serde(default = "default_min_blob_base_fee")]
    pub min_blob_base_fee: u128,

    /// How fast the price of blob gas follows the excess, fork by fork: the `BLOB_BASE_FEE_UPDATE_FRACTION` of the chain. Ethereum's unless a chain sets its own.
    #[serde(default)]
    pub blob_fee_fractions: BlobFeeFractions,
}

/// The blob gas price update fraction of the fork that introduced blobs and of each later fork that sets one (EIP-7691, EIP-7892).
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct BlobFeeFractions {
    pub cancun: u64,
    pub prague: u64,
    pub bpo1: u64,
    pub bpo2: u64,
}

impl Default for BlobFeeFractions {
    /// Ethereum's: EIP-4844, EIP-7691 and the two blob-parameter-only forks of EIP-7892.
    fn default() -> Self {
        Self {
            cancun: 3338477,
            prague: 5007716,
            bpo1: 8346193,
            bpo2: 11684671,
        }
    }
}

fn default_min_blob_base_fee() -> u128 {
    1
}

impl Default for ForkSchedule {
    fn default() -> Self {
        ForkSchedule {
            // u64::MAX represents a fork timestamp that is effectively "not set" or "in the future" or "not activated yet"
            frontier_timestamp: u64::MAX,
            homestead_timestamp: u64::MAX,
            dao_timestamp: u64::MAX,
            tangerine_timestamp: u64::MAX,
            spurious_dragon_timestamp: u64::MAX,
            byzantium_timestamp: u64::MAX,
            constantinople_timestamp: u64::MAX,
            petersburg_timestamp: u64::MAX,
            istanbul_timestamp: u64::MAX,
            muir_glacier_timestamp: u64::MAX,
            berlin_timestamp: u64::MAX,
            london_timestamp: u64::MAX,
            arrow_glacier_timestamp: u64::MAX,
            gray_glacier_timestamp: u64::MAX,
            paris_timestamp: u64::MAX,
            shanghai_timestamp: u64::MAX,
            cancun_timestamp: u64::MAX,
            prague_timestamp: u64::MAX,
            osaka_timestamp: u64::MAX,
            bpo1_timestamp: u64::MAX,
            bpo2_timestamp: u64::MAX,
            amsterdam_timestamp: u64::MAX,

            bedrock_timestamp: u64::MAX,
            regolith_timestamp: u64::MAX,
            canyon_timestamp: u64::MAX,
            delta_timestamp: u64::MAX,
            ecotone_timestamp: u64::MAX,
            fjord_timestamp: u64::MAX,
            granite_timestamp: u64::MAX,
            holocene_timestamp: u64::MAX,
            isthmus_timestamp: u64::MAX,
            jovian_timestamp: u64::MAX,

            min_blob_base_fee: default_min_blob_base_fee(),
            blob_fee_fractions: BlobFeeFractions::default(),
        }
    }
}

impl ForkSchedule {
    /// Get the blob base fee update fraction for a given timestamp.
    /// EIP-7691 changes the Prague fraction; EIP-7892 permits later BPO changes. A chain that sets
    /// its own fractions (`blob_fee_fractions`) is read from them in every fork.
    pub fn get_blob_base_fee_update_fraction(&self, timestamp: u64) -> u64 {
        let fractions = &self.blob_fee_fractions;
        if self.bpo2_timestamp != u64::MAX && timestamp >= self.bpo2_timestamp {
            fractions.bpo2
        } else if self.bpo1_timestamp != u64::MAX && timestamp >= self.bpo1_timestamp {
            fractions.bpo1
        } else if self.prague_timestamp != u64::MAX && timestamp >= self.prague_timestamp {
            fractions.prague
        } else {
            fractions.cancun
        }
    }

    /// The price of one unit of blob gas in a block with `excess_blob_gas` and `timestamp`, by the
    /// chain's own floor and update fraction.
    pub fn blob_gas_price(&self, excess_blob_gas: u64, timestamp: u64) -> u128 {
        alloy::eips::eip4844::fake_exponential(
            self.min_blob_base_fee,
            excess_blob_gas as u128,
            self.get_blob_base_fee_update_fraction(timestamp) as u128,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blob_prices_follow_each_activation_boundary() {
        let forks = ForkSchedule {
            prague_timestamp: 10,
            osaka_timestamp: 20,
            bpo1_timestamp: 30,
            bpo2_timestamp: 40,
            ..Default::default()
        };
        for (timestamp, fraction) in [
            (9, 3338477),
            (10, 5007716),
            (19, 5007716),
            (20, 5007716),
            (29, 5007716),
            (30, 8346193),
            (39, 8346193),
            (40, 11684671),
        ] {
            assert_eq!(forks.get_blob_base_fee_update_fraction(timestamp), fraction);
        }
    }

    #[test]
    fn the_blob_price_floor_is_one_wei_unless_a_chain_sets_its_own() {
        assert_eq!(ForkSchedule::default().min_blob_base_fee, 1);
    }

    #[test]
    fn a_chain_that_sets_its_fractions_is_read_from_them_in_every_fork() {
        let forks = ForkSchedule {
            prague_timestamp: 10,
            bpo1_timestamp: 30,
            bpo2_timestamp: 40,
            blob_fee_fractions: BlobFeeFractions {
                cancun: 1,
                prague: 2,
                bpo1: 3,
                bpo2: 4,
            },
            ..Default::default()
        };
        for (timestamp, fraction) in [(9, 1), (10, 2), (29, 2), (30, 3), (40, 4)] {
            assert_eq!(forks.get_blob_base_fee_update_fraction(timestamp), fraction);
        }
    }

    #[test]
    fn the_blob_price_is_made_from_the_floor_and_the_fraction_of_the_chain() {
        let ethereum = ForkSchedule::default();
        assert_eq!(ethereum.blob_gas_price(0, 0), 1);
        let excess = 20_000_000;
        let gnosis = ForkSchedule {
            min_blob_base_fee: 1_000_000_000,
            blob_fee_fractions: BlobFeeFractions {
                cancun: 1112826,
                prague: 1112826,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(gnosis.blob_gas_price(0, 0), 1_000_000_000);
        assert_eq!(
            gnosis.blob_gas_price(excess, 0),
            alloy::eips::eip4844::fake_exponential(1_000_000_000, excess as u128, 1112826)
        );
        assert_ne!(gnosis.blob_gas_price(excess, 0), ethereum.blob_gas_price(excess, 0));
    }
}
