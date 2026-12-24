// @ts-check
// The queue as it was last heard: its groups, the payments in them, and where each stands, in vB from the front.
/** @import { Look, Payment } from "./server.js" */

/** @type {WeakMap<Payment[], Float64Array>} */
const places = new WeakMap();
/** Where each payment of a group begins inside it, and the group's end; reckoned once. @param {Payment[]} list */
function within(list) {
  let from = places.get(list);
  if (!from) {
    from = new Float64Array(list.length + 1);
    for (let i = 0; i < list.length; i++) from[i + 1] = from[i] + list[i].v;
    places.set(list, from);
  }
  return from;
}

export class Queue {
  /** @type {Payment[][]} */ lists = [];
  /** Where each group begins, those behind them last, then the end. */ starts = [0];
  /** @type {Look["rest"]} */ rest = null;
  /** The look before, and how much of the queue's front has gone since. */ old = { lists: /** @type {Payment[][]} */ ([]), starts: [0], gone: 0 };

  /** @param {Look} look @param {boolean} ran a block has just taken the first group */
  look({ lists, sizes, rest }, ran) {
    this.old = { lists: this.lists, starts: this.starts, gone: ran ? this.first : 0 };
    this.lists = lists;
    this.rest = rest;
    this.starts = [0];
    lists.forEach((list, k) => this.starts.push(this.starts[k] + (list.length ? within(list)[list.length] : (sizes[k] ?? 0))));
    this.starts.push(this.read + (rest?.v ?? 0));
  }
  /** Where the first group ends. */
  get first() { return this.starts[1] ?? 0; }
  /** Where the groups end that are read payment by payment, once `starts` has them all. */
  get read() { return this.starts[this.lists.length]; }
  get end() { return this.starts[this.starts.length - 1]; }

  /** The group at a place. @param {number} place */
  groupAt(place) {
    let k = 0;
    while (k < this.starts.length - 2 && this.starts[k + 1] <= place) k++;
    return k;
  }
  /** A payment by its id, and the place of its middle; undefined when it isn't in a group that was read. @param {string} id */
  find(id) {
    for (const [k, list] of this.lists.entries()) {
      const i = list.findIndex((p) => p.id === id);
      if (i >= 0) return { payment: list[i], place: this.starts[k] + within(list)[i] + list[i].v / 2 };
    }
  }
  /** Where a group's edge was before this look: it moves with the first payment behind it. @param {number} k */
  edge(k) {
    const { old } = this;
    for (const { id } of (this.lists[k] ?? []).slice(0, 3)) for (const n of [k, k - 1, k + 1]) {
      const i = old.lists[n]?.findIndex((p) => p.id === id) ?? -1;
      if (i >= 0) return old.starts[n] + within(old.lists[n])[i] - old.gone;
    }
    return this.starts[k];
  }
}
