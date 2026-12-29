# orivon branch

This branch is Helios built for Gnosis Chain, based on the upstream tag `0.12.0`. Every change is a
commit on top of that tag; upstream history and files are untouched apart from those commits.
Licensed under MIT (`LICENSE` unchanged). It is built as a WebAssembly package for the web and ships
beside the npm package `@a16z/helios`, never instead of it: Ethereum keeps the upstream build.

## What it adds

- `ConsensusSpec::seconds_per_slot()`: the slot time is a parameter of the consensus preset (12 by
  default, 6 for the minimal preset), read by the four places that used the constant 12. This is the
  shape of upstream pull request 809.
- `GnosisConsensusSpec`: 16 slots per epoch, 512 epochs per sync committee period, 8 withdrawals per
  payload, 5 second slots. Every other parameter equals mainnet's.
- The `gnosis` network: chain 100, genesis time 1638993340, the genesis validators root, the fork
  versions and epochs, and the execution fork timestamps. It has no built-in checkpoint and no
  built-in consensus server. Its checkpoint age limit is 10 hours (36000 seconds, the weak
  subjectivity period of this chain rounded down), enforced as an error.
- The builder chooses the preset from the chain id: 100 builds with `GnosisConsensusSpec`, every
  other chain with the mainnet preset. Mainnet, Sepolia and Hoodi behave as at `0.12.0`.
- `helios-ts` accepts the network name `gnosis`, and refuses to start a network that has no built-in
  checkpoint when it is not given one.
- A network the checkpoint fallback list does not cover is an error where it was a panic.
- `ForkSchedule::min_blob_base_fee` and `ForkSchedule::blob_fee_fractions`: the floor of the blob base fee (1 wei, 1 gwei on Gnosis) and the update
  fraction of each fork (Ethereum's 3338477, 5007716, 8346193 and 11684671; 1112826 in Cancun and in Prague on Gnosis, whose blob target is 1 and maximum 2),
  and `ForkSchedule::blob_gas_price`, which makes the price from both. The check of a receipt's `blobGasPrice`, `eth_blobBaseFee` and the EVM of a local call
  (`BLOBBASEFEE`, and the check of a blob transaction's fee cap) all read it. Gnosis Chain's servers price a blob at 1 gwei by its own fraction, so the check
  refused the receipts of every block that holds a blob transaction once blob gas was in excess. The values are Gnosis's own, from two primary sources:
  - the `blobSchedule` of Nethermind's Gnosis chainspec, one entry, `cancun`, `target` 1, `max` 2, `baseFeeUpdateFraction` `0x10fafa` (1112826), and `eip4844MinBlobGasPrice`
    `0x3b9aca00` (1 gwei), with no later entry, so no fork changes them:
    https://github.com/NethermindEth/nethermind/blob/d4214ddddf446cf75762699ea56e0c9829e7025d/src/Nethermind/Chains/gnosis.json
  - gnosischain/specs at commit 045d46d6db96a39b4d91485f9783474c13546ac9: `network-upgrades/dencun.md` (`MIN_BLOB_GASPRICE` 1000000000, `TARGET_BLOB_GAS_PER_BLOCK` 131072,
    `MAX_BLOB_GAS_PER_BLOCK` 262144, `BLOB_GASPRICE_UPDATE_FRACTION` 1112826) and `network-upgrades/pectra.md` (the blob schedule "is kept equal to the Dencun hard-fork":
    `BLOB_BASE_FEE_UPDATE_FRACTION_PRAGUE` 1112826). `network-upgrades/fusaka.md` says Gnosis "intends to set a different blob target and max schedule than Ethereum, TBD":
    until a blob-parameter-only fork is published, Gnosis's BPO timestamps stay at the maximum, and a schedule that sets one must set its fractions too.
  The client does not compute the excess blob gas of a block (it reads it from the proven header), so the target and the maximum are not used.
- A receipt that reports `blobGasUsed` as 0 for a transaction that carries no blobs matches one that leaves the field out. Some execution servers (Gnosis Chain's among them)
  put the 0 in every receipt, and the check refused the receipts of every block, so `eth_getLogs` and `eth_getTransactionReceipt` never answered. The field is not part of the consensus
  receipt the trie root proves.

## Build

```sh
export RUSTUP_HOME=...      # rustup install, stable toolchain with the wasm32-unknown-unknown target
export CARGO_HOME=...
export WASM_BINDGEN=...     # wasm-bindgen 0.2.100, the version Cargo.lock pins
export WASM_OPT=...         # binaryen's wasm-opt
orivon/build.sh             # dist/pkg/, dist/lib.ts, dist/LICENSE, dist/SHA256SUMS
```

`CARGO_TARGET_DIR`, `OUT_DIR`, `CARGO_JOBS` (default 2) and `SOURCE_DATE_EPOCH` (default the commit
time of tag `0.12.0`, as in the recorded build) are optional. The script refuses a rustc, wasm-bindgen
or wasm-opt other than the versions below. The output carries no builder path: the cargo home, the rustup home and
the checkout are mapped to `/cargo`, `/rustup` and `/src`, and symbol names are stripped.

Versions this was built and checked with: rustc 1.98.1 (48a229cea 2026-09-01, the tag pins 1.94.0 in
`rust-toolchain.toml`, which a direct `cargo` ignores), wasm-bindgen-cli 0.2.100, wasm-opt
`version_133` (SHA-256 of the release archive `binaryen-version_133-x86_64-linux.tar.gz`:
`2dc9c7813f5375db93d96ead4b78222fcc3e2677bbb832297af4797782a37489`), node 24 for the smoke test.
A different compiler gives a different file, so the hash below belongs to this toolchain.

Run `cargo` and `rustfmt` in this checkout only with the `RUSTUP_HOME` above on the path. A rustup
proxy from another home reads `rust-toolchain.toml` and downloads toolchain 1.94.0 into that home.

## The recorded build

Built from a clean tree with `SOURCE_DATE_EPOCH=1791236881` (the commit time of tag `0.12.0`):

```
034198debb695f2909bc328852d85e4cf53170b381c211b0a85ee5041ddc2576  pkg/index_bg.wasm
0dc3ab81a08156e12fdc79c5ef4d3261b8884f5932aad223db42dab4ecff92e2  pkg/index.js
55659971e4b5105dd27c895efdfff87af398b9b0fec06898199fb456c1b05f0e  pkg/index.d.ts
849acd1b6d676bac0134052869fe087fe2f1e97c1498b75193edabb5c1d9a948  pkg/index_bg.wasm.d.ts
b0277993dc1da454ca28ccd834445ebc3c3ae2c275492bfaa544df0c2c5c0307  lib.ts
a6dcee4c8f9d8c83ddb9226e7ab201e7263404c2870f299db46ed7b8767aafb9  LICENSE
```

The tree recorded above (through commit 12) was built twice, from fresh clones at different paths with their own
target directories, and gave byte-identical files: the same `SHA256SUMS`. No file contains a builder path. The hash holds for any commit that leaves the Rust
sources, `Cargo.lock` and `orivon/build.sh` alone.

Time and memory of one clean build on an 8-core machine, `CARGO_JOBS=2`: 3 min 32 s wall (5 min 15 s with `CARGO_JOBS=1`), largest process
1.3 GB resident. The WebAssembly file is 3,191,186 bytes.

Loading the package outside Orivon:

```sh
node orivon/smoke.mjs <dist>                       # offline: the network exists, its refusals hold
node orivon/smoke.mjs <dist> --live <checkpoint> <consensus-url> <execution-url>
```

`--live` starts a client from a finalized block root of the last few hours, waits for it to sync and
proves the head and the code of a contract. The root is the first block of a finalized epoch that
the consensus server can bootstrap, for example from `/eth/v1/beacon/headers/finalized` and
`/eth/v1/beacon/blocks/<slot>/root`.

## Tests

```sh
cargo test -p helios-consensus-core
cargo test -p helios-ethereum --lib --test gnosis --test sync
```

`ethereum/tests/gnosis.rs` runs on answers recorded from a live Gnosis beacon node
(`ethereum/testdata/gnosis/`) with a fixed clock. The preset and network constants are compared one
by one with the node's own `/eth/v1/config/spec`, `/eth/v1/beacon/genesis` and fork schedule. The
recorded bootstrap, updates and finality update verify. A tampered or swapped signature, a changed
participant set, a tampered attested or finalized header, execution payload, finality branch,
committee or committee branch, a wrong genesis root or checkpoint, another network's fork versions,
a clock behind the signature, a 12 second clock and the mainnet preset are each rejected, for the
reason the test names. Changing any single Gnosis constant fails at least one of them.

## Known limits

- Execution forks before Shanghai are set to 0: the client only proves blocks from the last hours.
- Receipts and transactions older than 8191 blocks (11.4 hours on this chain) cannot be
  authenticated through the EIP-2935 history contract.
- `eth_getLogs` proves that every returned log is in a proven receipt, not that none is missing.
- Checkpoint age, not the 14 days of the other networks, bounds the root: a laptop that slept for
  more than 10 hours needs a fresh root.

## Commits on top of 0.12.0

1. The slot time is a parameter of the consensus spec.
2. Add the Gnosis Chain consensus preset.
3. Add the gnosis network.
4. A network without checkpoint fallback services is an error, not a panic.
5. The builder chooses the consensus preset by network.
6. `helios-ts` accepts the gnosis network.
7. Test the Gnosis preset, network and proofs against recorded answers.
8. `orivon/build.sh` and `orivon/smoke.mjs`.
9. `orivon/README.md`: this file.
10. A receipt that reports 0 blob gas for a transaction without blobs is the one that reports none.
11. The price of blob gas has a floor per chain, 1 gwei on Gnosis, which the check of a receipt uses.
12. The update fraction of the blob gas price is per chain and per fork, Gnosis's own on Gnosis, and `eth_blobBaseFee` and a local call use the chain's floor and fraction.

## Moving to a newer Helios

Rebase the commits onto the new tag and read what upstream absorbed: pull request 809 would remove
commit 1. Run the tests, build twice from clean trees at different paths, compare the two
`SHA256SUMS`, run `smoke.mjs` offline and live, and record the new hash here.
