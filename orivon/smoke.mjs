// Loads the built package in Node and checks it, without leaving the machine unless asked to.
//
//   node orivon/smoke.mjs <dist-dir>
//       Offline: the package loads, the gnosis network exists, and a client given no checkpoint, a
//       malformed checkpoint or an unknown network is refused.
//
//   node orivon/smoke.mjs <dist-dir> --live <checkpoint> <consensus-url> <execution-url>
//       Also starts a client from <checkpoint> against the two servers, waits until it has synced and
//       prints the head it proved and the balance of a known account. The checkpoint must be a
//       finalized block root from the last few hours, for example from
//       <consensus-url>/eth/v1/beacon/headers/finalized (any epoch's first block that the server
//       can bootstrap).
//
// Exit status 0 when every check passed.
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const [dist, flag, checkpoint, consensus, execution] = process.argv.slice(2)
if (dist === undefined) {
  console.error('usage: node orivon/smoke.mjs <dist-dir> [--live <checkpoint> <consensus-url> <execution-url>]')
  process.exit(2)
}

// Helios's timer panics unless it finds a worker-like global scope.
globalThis.WorkerGlobalScope = class WorkerGlobalScope {
  static [Symbol.hasInstance] (value) { return value === globalThis }
}

const pkg = resolve(dist, 'pkg')
const mod = await import(pathToFileURL(join(pkg, 'index.js')).href)
mod.initSync({ module: readFileSync(join(pkg, 'index_bg.wasm')) })

let failed = 0
function check (name, ok, detail = '') {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${detail === '' ? '' : `: ${detail}`}`)
  if (!ok) failed += 1
}

function constructs (network, root) {
  try {
    const client = new mod.EthereumClient('http://127.0.0.1:1', undefined, 'http://127.0.0.1:1', network, root, 'config')
    return { client }
  } catch (error) {
    return { error: String(error?.message ?? error) }
  }
}

const aRoot = '0x1b069cc1229471405502971e0fda97c37b11fc0d7ff0acba2ae967645a1f4548'
const gnosis = constructs('gnosis', aRoot)
check('the gnosis network is built in', gnosis.client !== undefined, gnosis.error)
if (gnosis.client !== undefined) {
  check('its chain id is 100', gnosis.client.chain_id() === 100n || gnosis.client.chain_id() === 100)
  await gnosis.client.shutdown()
}
for (const [label, root] of [['no checkpoint', undefined], ['a malformed checkpoint', '0x1234'], ['the zero checkpoint', `0x${'00'.repeat(32)}`]]) {
  const result = constructs('gnosis', root)
  check(`gnosis refuses ${label}`, result.error !== undefined && result.error.includes('no built-in checkpoint'), result.error ?? 'it started')
}
const unknown = constructs('gnosiss', aRoot)
check('an unknown network is refused', unknown.error !== undefined && unknown.error.includes('invalid network'), unknown.error ?? 'it started')
const mainnet = constructs('mainnet', undefined)
check('mainnet still starts from its built-in checkpoint', mainnet.client !== undefined, mainnet.error)
if (mainnet.client !== undefined) {
  check('its chain id is 1', mainnet.client.chain_id() === 1n || mainnet.client.chain_id() === 1)
  await mainnet.client.shutdown()
}

if (flag === '--live') {
  const client = new mod.EthereumClient(execution, undefined, consensus, 'gnosis', checkpoint, 'config')
  const started = Date.now()
  try {
    await client.wait_synced()
  } catch (error) {
    check('the client synced from the checkpoint', false, String(error?.message ?? error))
    process.exit(1)
  }
  check('the client synced from the checkpoint', true, `${String(Date.now() - started)} ms`)
  const head = Number(BigInt(await client.get_block_number()))
  console.log(`head proved by the sync committee: block ${String(head)}`)
  check('the proved head is a Gnosis block number', head > 40_000_000)
  const wxdai = '0xe91d153e0b41518a2ce8dd3d7944fa863463a97d'
  const code = await client.get_code(wxdai, 'latest')
  check('the code of WXDAI is proven against the state root', code.length > 100, `${String((code.length - 2) / 2)} bytes`)
  await client.shutdown()
}

process.exit(failed === 0 ? 0 : 1)
