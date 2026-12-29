// Usage: node scripts/prepare-release.mjs <package artifacts> <output folder>
// Verifies the signed packages against the embedded public key and prepares every release file.
import assert from 'node:assert/strict'
import { createHash, createPublicKey, verify } from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'

const REPOSITORY = 'https://github.com/Thiagojm/ai-skill-manager-rs'
const [input, output] = process.argv.slice(2)
assert(input && output, 'Usage: prepare-release.mjs <package artifacts> <output folder>')

const root = path.join(import.meta.dirname, '..')
const config = JSON.parse(fs.readFileSync(path.join(root, 'src-tauri/tauri.conf.json'), 'utf8'))
const { version } = config
const lines = (base64) => Buffer.from(base64, 'base64').toString('utf8').split(/\r?\n/)
const publicKey = Buffer.from(lines(config.plugins.updater.pubkey)[1], 'base64')
const ed25519 = createPublicKey({
  key: Buffer.concat([Buffer.from('302a300506032b6570032100', 'hex'), publicKey.subarray(10)]),
  format: 'der',
  type: 'spki',
})

// Minisign format: 2-byte algorithm, 8-byte key id, 64-byte signature.
function checkSignature(name, data, signature) {
  const [, encoded, comment, globalSignature] = lines(signature)
  const raw = Buffer.from(encoded, 'base64')
  assert.equal(raw.subarray(0, 2).toString(), 'ED', `${name}: unexpected signature algorithm`)
  assert(raw.subarray(2, 10).equals(publicKey.subarray(2, 10)), `${name}: signed with a different key`)
  const digest = createHash('blake2b512').update(data).digest()
  assert(verify(null, digest, ed25519, raw.subarray(10)), `${name}: invalid signature`)
  const trusted = comment.replace(/^trusted comment: /, '')
  const signed = Buffer.concat([raw.subarray(10), Buffer.from(trusted)])
  assert(verify(null, signed, ed25519, Buffer.from(globalSignature, 'base64')), `${name}: invalid trusted comment`)
  assert(trusted.split('\t').includes(`version:${version}`), `${name}: not signed for version ${version}`)
}

const platforms = {}
const sums = []
const commits = new Set()
fs.mkdirSync(output, { recursive: true })
for (const [artifact, target, suffix] of [
  ['windows-x64', 'windows-x86_64', '-setup.exe'],
  ['ubuntu-amd64', 'linux-x86_64', '.deb'],
]) {
  const folder = path.join(input, artifact)
  const packages = fs.readdirSync(folder).filter((file) => file.endsWith(suffix))
  assert.equal(packages.length, 1, `${artifact}: expected one package`)
  const data = fs.readFileSync(path.join(folder, packages[0]))
  const signature = fs.readFileSync(path.join(folder, `${packages[0]}.sig`), 'utf8').trim()
  checkSignature(packages[0], data, signature)
  const name = packages[0].replaceAll(' ', '.') // GitHub publishes spaces as periods.
  assert(name.includes(`_${version}_`), `${name}: unexpected version`)
  fs.writeFileSync(path.join(output, name), data)
  sums.push(`${createHash('sha256').update(data).digest('hex')}  ${name}\n`)
  platforms[target] = { signature, url: `${REPOSITORY}/releases/download/v${version}/${name}` }
  commits.add(fs.readFileSync(path.join(folder, 'SOURCE_COMMIT.txt'), 'utf8'))
}
const installer = 'install-omarchy.sh'
const script = fs.readFileSync(path.join(root, 'scripts', installer))
fs.writeFileSync(path.join(output, installer), script)
sums.push(`${createHash('sha256').update(script).digest('hex')}  ${installer}\n`)
assert.equal(commits.size, 1, 'Packages come from different commits')

const changes = fs
  .readFileSync(path.join(root, `docs/releases/v${version}.md`), 'utf8')
  .match(/^## Changes\r?\n([\s\S]*?)(?=^## |$(?![\s\S]))/m)
assert(changes, `docs/releases/v${version}.md needs a Changes section`)
const notes = changes[1].replaceAll('\r\n', '\n').trim()
fs.writeFileSync(path.join(output, 'latest.json'), `${JSON.stringify({ version, notes, pub_date: new Date().toISOString(), platforms }, null, 2)}\n`)
fs.writeFileSync(path.join(output, 'SHA256SUMS.txt'), sums.join(''))
fs.writeFileSync(path.join(output, 'SOURCE_COMMIT.txt'), [...commits][0])
