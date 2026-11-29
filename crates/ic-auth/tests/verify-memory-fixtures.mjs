// Independent schema-2 and schema-3 packing and OpenSSL signatures for retained-state cases.
// Public test seed and protocol framing follow the pinned reference described in
// fixtures/README.md. No replacement Rust codec or cryptography is used.
import { createHash, createPrivateKey, createPublicKey, sign, verify } from 'node:crypto';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
// Installed hosts advance in real nanoseconds; reuse the same independent packer.
const host = process.argv[2] === '--host';
const origin = 2_000_000_000_000_000_000n;
const time = n => host ? origin + BigInt(n) * 1_000_000_000n : BigInt(n);
const hash = b => createHash('sha256').update(b).digest();
const uint = (n, size) => { const b = Buffer.alloc(size); if (size === 8) b.writeBigUInt64BE(BigInt(n)); else b.writeUIntBE(n, 0, size); return b; };
const sized = b => Buffer.concat([uint(b.length, 4), b]);
const text = s => sized(Buffer.from(s));
const keyFromSeed = seed => createPrivateKey({ key: Buffer.concat([
  Buffer.from('302e020100300506032b657004220420', 'hex'), seed,
]), format: 'der', type: 'pkcs8' });
const rawPublicKey = key => key.export({ format: 'der', type: 'spki' }).subarray(12);
const privateKey = keyFromSeed(Buffer.from(Array.from({ length: 32 }, (_, i) => i)));
const publicKey = createPublicKey(privateKey);
const key = rawPublicKey(publicKey);
const keyBinding = hash(key);

function addVector(vectors, name, browserKey, subject, nonce, start, deadline, issued, expires, { slot = 0, generation = 1, issuer = 1, wide = false, ext = null } = {}) {
  const scopes = wide ? Array.from({ length: 32 }, (_, i) => `s${String(i).padStart(2, '0')}${'x'.repeat(61)}`) : ['read'];
  const role = wide ? 'r'.repeat(64) : 'user';
  assert(scopes.every(s => s.length <= 64));
  const claims = Buffer.concat([
    Buffer.from('IC-AUTH-PORTABLE-CREDENTIAL\0'), uint(ext ? 3 : 2, 2), Buffer.of(1),
    Buffer.alloc(32, 0x11), Buffer.alloc(32, 0x22), sized(Buffer.of(issuer)), keyBinding, browserKey,
    sized(subject), ext ? sized(ext) : Buffer.alloc(0), Buffer.of(slot), uint(generation, 8), uint(start, 8), uint(deadline, 8),
    uint(issued, 8), uint(expires, 8), nonce, uint(1, 4), text(role), uint(scopes.length, 4), ...scopes.map(text),
  ]);
  const digest = hash(claims), signature = sign(null, digest, privateKey);
  assert(verify(null, digest, publicKey, signature));
  const caller = Buffer.concat([createHash('sha224').update(Buffer.concat([
    Buffer.from('302a300506032b6570032100', 'hex'), browserKey,
  ])).digest(), Buffer.of(2)]);
  vectors.set(`${name}-claims`, claims);
  vectors.set(`${name}-signature`, signature);
  vectors.set(`${name}-caller`, caller);
}

function capacityVector(vectors, name, account, issuedMs, lifetimeMs) {
  const id = uint(account, 4);
  const browserKey = rawPublicKey(createPublicKey(keyFromSeed(Buffer.concat([id, Buffer.alloc(28)]))));
  const issued = origin + BigInt(issuedMs) * 1_000_000n;
  const expires = issued + BigInt(lifetimeMs) * 1_000_000n;
  addVector(vectors, name, browserKey, id,
    Buffer.concat([id, uint(issuedMs, 4), Buffer.alloc(8)]), issued, expires, issued, expires);
}

function printVectors(vectors) {
  process.stdout.write(Array.from(vectors, ([name, bytes]) => `${name}\t${bytes.toString('hex')}\n`).join(''));
}

function capacityVectors() {
  const vectors = new Map();
  for (let i = 0; i < 10_000; i++) {
    capacityVector(vectors, `capacity-${i}`, i, 25_000 + 200 * Math.floor(i / 32), 100);
  }
  capacityVector(vectors, 'overflow', 10_000, 90_000, 45_000);
  printVectors(vectors);
}

function memoryVectors() {
  const expected = new Map([['public-key', key], ['key-binding', keyBinding]]);
  for (const [name, browser, generation, issued, nonce, subject, start = 10, deadline = 100, slot = 0, issuer = 1, expires = issued + 10, wide = false] of [
    ['initial', 0x44, 1, 20, 0x55, 2], ['renewal', 0x44, 1, 21, 0x56, 2],
    ['registered', 0x44, 1, 20, 0x55, 2], ['registered-renewal', 0x44, 1, 21, 0x56, 2],
    ['max-ext', 0x44, 1, 20, 0x55, 2],
    ['replacement', 0x45, 2, 22, 0x57, 2], ['third', 0x46, 3, 23, 0x58, 2],
    ['rebound', 0x44, 1, 20, 0x59, 3], ['late-old', 0x44, 1, 35, 0x60, 2],
    ['future', 0x47, 1, 120, 0x61, 3, 110, 200],
    ['other-device', 0x48, 1, 20, 0x62, 2, 10, 100, 1],
    ['other-issuer', 0x49, 1, 20, 0x63, 2, 10, 100, 0, 3],
    ...(host ? [['other-account', 0x50, 1, 20, 0x64, 3],
      ['mixed-early', 0x60, 1, 20, 0x60, 50, 10, 28, 0, 1, 28],
      ['mixed-middle', 0x61, 1, 20, 0x61, 51, 10, 45, 0, 1, 30],
      ['mixed-late', 0x62, 1, 20, 0x62, 52, 10, 100, 0, 1, 40],
      ['wide-scopes', 0x70, 1, 20, 0x70, 53, 10, 100, 0, 1, 30, true],
      ...Array.from({ length: 32 }, (_, i) => [`population-${i}`, 0x80 + i, 1, 20, 0x80 + i, 10 + i])] : []),
  ]) {
    const ext = name === 'max-ext' ? Buffer.alloc(4096, 0xfc) : name.startsWith('registered') ? Buffer.alloc(16, 0xab) : null;
    addVector(expected, name, Buffer.alloc(32, browser), Buffer.of(subject), Buffer.alloc(16, nonce),
      time(start), time(deadline), time(issued), time(expires), { slot, generation, issuer, wide, ext });
  }
  // Cross-check the initial case against the separately retained reference vector.
  const reference = new Map(readFileSync(new URL('fixtures/ed25519.tsv', import.meta.url), 'utf8').trim().split('\n').map(l => l.split('\t')));
  if (!host) {
    assert.equal(expected.get('initial-claims').toString('hex'), reference.get('claims'));
    assert.equal(expected.get('initial-signature').toString('hex'), reference.get('signature'));
  }
  if (host || process.argv[2] === '--print') {
    printVectors(expected);
  } else {
    const saved = new Map(readFileSync(new URL('fixtures/memory.tsv', import.meta.url), 'utf8').trim().split('\n').map(l => l.split('\t')));
    assert.equal(saved.size, expected.size);
    for (const [name, bytes] of expected) assert.equal(saved.get(name), bytes.toString('hex'), name);
    console.log('Verified twelve independent memory admission credentials with Node/OpenSSL');
  }
}

if (process.argv[2] === '--host-capacity') capacityVectors();
else memoryVectors();
