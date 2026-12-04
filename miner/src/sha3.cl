// Keccak-f[1600] / SHA3-256 for the Lattice header (80-byte prefix + 8-byte nonce = 88 bytes, one block).

__constant ulong RC[24] = {
  0x0000000000000001UL, 0x0000000000008082UL, 0x800000000000808aUL, 0x8000000080008000UL,
  0x000000000000808bUL, 0x0000000080000001UL, 0x8000000080008081UL, 0x8000000000008009UL,
  0x000000000000008aUL, 0x0000000000000088UL, 0x0000000080008009UL, 0x000000008000000aUL,
  0x000000008000808bUL, 0x800000000000008bUL, 0x8000000000008089UL, 0x8000000000008003UL,
  0x8000000000008002UL, 0x8000000000000080UL, 0x000000000000800aUL, 0x800000008000000aUL,
  0x8000000080008081UL, 0x8000000000008080UL, 0x0000000080000001UL, 0x8000000080008008UL
};
__constant int ROT[25] = { 0, 1, 62, 28, 27, 36, 44, 6, 55, 20, 3, 10, 43, 25, 39, 41, 45, 15, 21, 8, 18, 2, 61, 56, 14 };
__constant int PI[25] = { 0, 10, 20, 5, 15, 16, 1, 11, 21, 6, 7, 17, 2, 12, 22, 23, 8, 18, 3, 13, 14, 24, 9, 19, 4 };

void keccak_f(ulong s[25]) {
  for (int r = 0; r < 24; r++) {
    ulong c[5], b[25];
    for (int x = 0; x < 5; x++) c[x] = s[x] ^ s[x + 5] ^ s[x + 10] ^ s[x + 15] ^ s[x + 20];
    for (int x = 0; x < 5; x++) {
      ulong d = c[(x + 4) % 5] ^ rotate(c[(x + 1) % 5], 1UL);
      for (int y = 0; y < 25; y += 5) s[y + x] ^= d;
    }
    for (int i = 0; i < 25; i++) b[PI[i]] = rotate(s[i], (ulong)ROT[i]);
    for (int y = 0; y < 25; y += 5)
      for (int x = 0; x < 5; x++) s[y + x] = b[y + x] ^ (~b[y + (x + 1) % 5] & b[y + (x + 2) % 5]);
    s[0] ^= RC[r];
  }
}

__kernel void search(__global const uchar* prefix, uint plen, __global const uchar* target, ulong base, __global ulong* out) {
  ulong nonce = base + get_global_id(0);
  uchar msg[136] = { 0 };
  for (uint i = 0; i < plen; i++) msg[i] = prefix[i];
  for (int i = 0; i < 8; i++) msg[plen + i] = (uchar)(nonce >> (8 * i));
  msg[plen + 8] = 0x06;
  msg[135] |= 0x80;

  ulong s[25] = { 0 };
  for (int i = 0; i < 17; i++) {
    ulong w = 0;
    for (int j = 0; j < 8; j++) w |= ((ulong)msg[i * 8 + j]) << (8 * j);
    s[i] ^= w;
  }
  keccak_f(s);

  // compare the 32-byte hash to the target, big endian
  for (int i = 0; i < 32; i++) {
    uchar h = (uchar)(s[i / 8] >> (8 * (i % 8)));
    if (h < target[i]) { *out = nonce; return; }
    if (h > target[i]) return;
  }
  *out = nonce;
}
