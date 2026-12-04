/**
 * A 32-bit unsigned number that is always the same for the same name, with every bit depending on
 * every character, so names that differ only at the end still pick different parts. FNV-1a, finished
 * with MurmurHash3's mixer.
 */
export const nameHash = (name: string) => {
  const fnv = [...name].reduce(
    (hash, character) => Math.imul(hash ^ (character.codePointAt(0) ?? 0), 16_777_619),
    2_166_136_261
  );
  const first = Math.imul(fnv ^ (fnv >>> 16), 0x85_eb_ca_6b);
  const second = Math.imul(first ^ (first >>> 13), 0xc2_b2_ae_35);

  return (second ^ (second >>> 16)) >>> 0;
};
