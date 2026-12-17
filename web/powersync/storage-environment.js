export const directories = Object.freeze({ data: 'app:/data', cache: 'app:/cache', temporary: 'app:/tmp' });
export const now = Date.now.bind(Date);
// File versions must distinguish writes across tabs and workers, even when
// their clocks agree. Capture the host's randomness before a module replaces it.
const fillRandom = crypto.getRandomValues.bind(crypto);
export const fileVersion = () => fillRandom(new Uint32Array(4)).join('-');
export const READ_BYTES = 12_582_900;
export const RESULT_LIMIT = 'storage result exceeds its byte limit';
export function parseReadRange(position, length, options, api = 'storage.fs.readRange()') {
  const nonNegative = n => typeof n === 'number' && Number.isSafeInteger(n) && n >= 0;
  const safeInt = n => typeof n === 'number' && Number.isSafeInteger(n);
  if (!nonNegative(position)) throw new TypeError(`${api}: position must be a non-negative safe integer`);
  if (!nonNegative(length)) throw new TypeError(`${api}: length must be a non-negative safe integer`);
  let expect = null;
  if (options !== undefined) {
    if (!options || typeof options !== 'object') throw new TypeError(`${api}: options must be an object`);
    const raw = options.expect;
    if (raw !== undefined) {
      if (!raw || typeof raw !== 'object') {
        throw new TypeError(`${api}: expect must be a stat (modifiedMs and size)`);
      }
      const modifiedMs = raw.modifiedMs, size = raw.size;
      if (!safeInt(modifiedMs) || !nonNegative(size)) {
        throw new TypeError(`${api}: expect must be a stat (modifiedMs and size)`);
      }
      expect = { modifiedMs, size };
    }
  }
  return { position, length, expect };
}
