// @ts-check
// Who waits, and what changed between two looks. Nothing here asks a server: it is told lists and says what became of whom.

/** A payment as the server lists it. @typedef {{ txid: string, fee: number, vsize: number, value: number, value_returned?: number }} Row */
/** `came`: new here; `rose`: waited already, behind the last one read; `left`: waits no more; `sunk`: pushed back behind the last one read.
 * @typedef {{ came: Int32Array, rose: Int32Array, left: Int32Array, sunk: Int32Array }} Change */

/** So many numbers rest before one is given again: whoever left is long out of the picture by then. */
const REST = 20_000;

/** By number: amount, what of it goes back to its sender (NaN: not told), fee, all in sats, size in vB, and the ID, 32 bytes each. @typedef {{ value: Float64Array, returned: Float64Array, fee: Float64Array, vsize: Float64Array, ids: Uint8Array }} Columns */

export class Line {
  /** Everybody read, by ID. @type {Map<string, number>} */ #numbers = new Map();
  /** The ID of each number in use. @type {(string | undefined)[]} */ #ids = [];
  /** @type {number[]} */ #free = [];
  /** @type {Columns} */ columns = { value: new Float64Array(0), returned: new Float64Array(0), fee: new Float64Array(0), vsize: new Float64Array(0), ids: new Uint8Array(0) };
  /** As last told: the order, and where each number stood in it (-1: nowhere). */
  order = new Int32Array(0);
  #place = new Int32Array(0);

  /** The number of a payment, a new one if it has none. @param {Row} row */
  add(row) {
    let n = this.#numbers.get(row.txid);
    if (n === undefined) {
      n = this.#free.length > REST ? /** @type {number} */ (this.#free.shift()) : this.#ids.length;
      this.#numbers.set(row.txid, n);
      this.#ids[n] = row.txid;
      if (n >= this.columns.value.length) this.#grow();
      this.columns.ids.subarray(32 * n, 32 * n + 32).setFromHex(row.txid);
    }
    const { value, returned, fee, vsize } = this.columns;
    value[n] = row.value;
    returned[n] = row.value_returned ?? NaN;
    fee[n] = row.fee;
    vsize[n] = row.vsize;
    return n;
  }
  #grow() {
    const size = Math.max(1024, 2 * this.columns.value.length), longer = (/** @type {Float64Array} */ was) => { const now = new Float64Array(size); now.set(was); return now; }, { value, returned, fee, vsize } = this.columns, ids = new Uint8Array(32 * size);
    ids.set(this.columns.ids);
    this.columns = { value: longer(value), returned: longer(returned), fee: longer(fee), vsize: longer(vsize), ids };
  }
  /** @param {string} id */ numberOf(id) { return this.#numbers.get(id); }
  /** @param {number} n */ idOf(n) { return /** @type {string} */ (this.#ids[n]); }

  /**
   * Takes a new order. Who stands in two groups (they were of two moments) keeps the first place. `ends`: where each group ends.
   * @param {Int32Array[]} groups @returns {{ change: Change, ends: number[] }}
   */
  take(groups) {
    const all = new Int32Array(groups.reduce((sum, list) => sum + list.length, 0)), place = new Int32Array(this.#ids.length).fill(-1), was = this.#place;
    let at = 0;
    const ends = groups.map((list) => {
      for (const n of list) if (place[n] === -1) { place[n] = at; all[at++] = n; }
      return at;
    }), order = all.slice(0, at);
    const old = (/** @type {number} */ n) => was[n] ?? -1;
    // Who stands behind the last one that stayed was behind the last one read before, or is now.
    const lastNow = order.findLastIndex((n) => old(n) !== -1), lastThen = this.order.findLastIndex((n) => place[n] !== -1);
    /** @type {number[]} */ const came = [], /** @type {number[]} */ rose = [], /** @type {number[]} */ left = [], /** @type {number[]} */ sunk = [];
    order.forEach((n, i) => { if (old(n) === -1) (i < lastNow ? came : rose).push(n); });
    this.order.forEach((n, i) => { if (place[n] === -1) (i < lastThen ? left : sunk).push(n); });
    const change = { came, rose, left, sunk };
    // Numbers nobody holds any more, those never told of among them.
    this.#ids.forEach((id, n) => {
      if (id === undefined || place[n] !== -1) return;
      this.#numbers.delete(id);
      this.#ids[n] = undefined;
      this.#free.push(n);
    });
    this.order = order;
    this.#place = place;
    return { change: /** @type {any} */ (Object.fromEntries(Object.entries(change).map(([name, list]) => [name, Int32Array.from(list)]))), ends };
  }
}
