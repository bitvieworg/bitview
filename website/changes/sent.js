// What code sends with a request, and whose address it travels with. It follows the names the code itself gives: from an
// option to the object it is in, to what that is called, to the request it goes into, to the address asked. Where the
// trail ends without an address, it says so and guesses nothing.
import { brackets } from "./code.js";

/**
 * Whose address: Bitview's, another site's, "unsaid" (one the code gets elsewhere, a server at a number, or either of two), "" where none is named.
 * @typedef {"ours" | "theirs" | "unsaid" | ""} Whose
 * @typedef {{ to: Whose, sends: boolean, kept: boolean }} Trail  `sends`: it goes into a request; `kept`: the code reads it itself too
 * An option: its name and its value, each with its place. `query`: written in an address; `short`: `{ from }`, a variable's name too.
 * @typedef {{ name: string, at: number, value: string, start: number, to: Whose, query?: true, kept?: boolean, short?: boolean }} Option
 */

/** An address, ours or a site's, a link of the API's, or a word that may be a variable's. */
const ADDRESS = /((?:https?:\/\/|(?<![\w.-]))(?:[\w-]+\.)*bitview\.space(?![\w-]|\.\w)(?::\d+)?)|https?:\/\/([^\s"'`/?#]*)|(\/api\/)|[A-Za-z_]\w*/g;
/** A name that is given something. (Go gives an error beside it: `u, err := …`.) */
const GIVEN = /([A-Za-z_]\w*)(["'\]]?)(?:,\s*(?:_|err)\b)?\s*(?::(?![:=])\s*[^=\n"'`{}(),;]{0,40}?)?(=(?![=>~])|:=|=>|:(?![:=]))\s*/g;
/** The calls that make an address of what they are given; what others return is an answer. */
const MAKES = /(?:^|\.)(?:url|uri|url_?parse|url_?join|env|environ\.get|env\.get|getenv|join|format|parse|str|string|[lr]?strip|trim\w*|replace|concat|sprintf|expect|unwrap\w*|query|create|extend|session)$|client$/i;
/** The calls that make options of what they are given, or text. */
const WRAPS = /(?:^|\.)(?:URLSearchParams|urlencode|http_build_query|dict|list|String|str|int|format|encodeURI\w*|stringify|Object\.entries|fromEntries|assign)$/;
/** What stands before options that are sent. */
const SENT = /\b(?:\w*[pP]arams|(?:\w+_)?query|qs|search|URLSearchParams|urlencode|http_build_query|Values)["']?\s*(?::[^=\n"'(){}]{1,40}=|(?:[=:(]|=>|:=)*)\s*(?:&|vec!|dict|list|new\s+URLSearchParams\()?\s*$/;
/** What stands before a type's fields, or a block. */
const FIELDS = /\b(?:interface|type|struct|class|enum)\s[^{;]*$/, BLOCK = /(?:\)|=>|\b(?:else|do|try|finally))\s*$/;
/** An option in an address, or at the start of a text that is added to one. */
const QUERY = /(?<!&)[?&](?:amp;)?([a-z]+)=(?!=)([^&\s"'`<>#\\)\]|]*)|(?:\s(?:-d|--data(?:-[a-z]+)?|--url-query)[\s=]*["']?|(?:\bURLSearchParams\(|[+."'`])\s*[frub]{0,2}["'`])([a-z]+)=(?!=)([\w-]*)/g;
/** A function by its name. */
const FUNCTION = /\b(?:def|function|func|fn)\s+(\w+)|\b(?:const|let|var)\s+(\w+)\s*=\s*(?:async\s*)?(?:\([^()]*\)|\w+)\s*(?::[^=\n]*)?=>/g;
/** What a line ends with that goes on in the next. (PHP adds texts with a dot.) */
const GOES_ON = /(?:[\\+(,&|=?:]|\|>|%>%|["']\s*\.)\s*$/;
/** How far a bracket is looked through. */
const NEAR = 4000;

/**
 * @param {{ text: string, bare: string, strings: { start: number, from: number, to: number, end: number }[] }} parts of code.js
 * @param {(at: number) => boolean} api whether the link that starts at `at` is one of Bitview's
 * @param {(name: string) => boolean} known whether a series has that name
 */
export function routes({ text, bare, strings }, api, known) {
  /** @type {ReturnType<typeof brackets> | undefined} */
  let made;
  const map = () => (made ??= brackets(bare));
  const ending = new Map(strings.map(({ start, end }) => [start, end]));
  const coded = (/** @type {number} */ at) => bare[at] !== " ";
  /** @param {Whose} a @param {Whose} b @returns {Whose} */
  const both = (a, b) => (a && b && a !== b ? "unsaid" : a || b);

  /** Whose addresses stand between two places, by themselves or by the names that hold them. @param {number} from @param {number} to */
  function whose(from, to) {
    /** @type {Whose} */
    let said = "";
    for (const { 0: found, 1: ours, 2: site, 3: link, index } of text.slice(from, to).matchAll(ADDRESS)) {
      const at = from + index;
      if (ours) said = both(said, "ours");
      else if (site !== undefined) said = both(said, api(at + found.length) ? "ours" : /\.[a-z]{2,}(?::\d+)?$/i.test(site) ? "theirs" : "unsaid");
      else if (link) said = both(said, api(at) ? "ours" : "");
      // (`{ base: … }` names what it gives, and holds nothing itself.)
      else if (/^\s*[:=](?![:=])/.test(text.slice(at + found.length, at + found.length + 9)) && /[{,(]\s*$/.test(text.slice(Math.max(0, at - 20), at))) continue;
      else if (coded(at) || text[at - 1] === "$" || text.startsWith("${", at - 2)) said = both(said, home(found));
    }
    return said;
  }

  /** Where the value that starts at `at` ends: at its line's end, unless it goes on. @param {number} at */
  function ended(at) {
    const { shut } = map(), last = Math.min(bare.length, at + NEAR);
    for (let i = at, empty = true; i < last; i++) {
      const sign = bare[i], quote = ending.get(i);
      if (quote) i = quote - 1;
      else if ("([{".includes(sign)) i = shut(i);
      else if (";,)]}".includes(sign)) return i;
      else if (sign === "\n" && !empty && !GOES_ON.test(text.slice(Math.max(at, i - 20), i)) && !/^\s*(?:[+?&|:]|\.\w)/.test(text.slice(i, i + 40))) return i;
      if (sign.trim() || quote) empty = false;
    }
    return last;
  }

  /** Where each name is given something. @type {Map<string, number[]> | undefined} */
  let gifts;
  /** @type {Map<string, Whose>} */
  const homes = new Map();
  /** Whose address a name holds. @param {string} name @returns {Whose} */
  function home(name) {
    if (!gifts) {
      gifts = new Map();
      for (const { 0: all, 1: name, 2: quote, 3: sign, index } of text.matchAll(GIVEN)) {
        if (sign === "=>" && !quote) continue;
        const held = gifts.get(name);
        if (held) held.push(index + all.length);
        else gifts.set(name, [index + all.length]);
      }
    }
    const given = gifts.get(name);
    if (!given) return "";
    let said = homes.get(name);
    if (said !== undefined) return said;
    homes.set(name, (said = ""));
    for (const at of given.slice(0, 20)) {
      const end = ended(at), calls = [...bare.slice(at, end).matchAll(/([\w.]*)\(/g)];
      if (/\$\(\s*(?!echo|printf)/.test(text.slice(at, at + 9)) || !calls.every(([, call]) => !call || MAKES.test(call))) continue;
      said = both(said, whose(at, end));
    }
    homes.set(name, said);
    return said;
  }

  /** The line at `at`, with those it goes on from and into. @param {number} at @returns {[from: number, to: number]} */
  function statement(at) {
    const start = (/** @type {number} */ i) => text.lastIndexOf("\n", i - 1) + 1, end = (/** @type {number} */ i) => (text.indexOf("\n", i) + 1 || text.length + 1) - 1;
    let from = start(at), to = end(at);
    while (from && at - from < NEAR && (GOES_ON.test(text.slice(Math.max(start(from - 1), from - 40), from)) || /^\s*[+.?&|]/.test(text.slice(from, to)))) from = start(from - 1);
    while (to < text.length && to - at < NEAR && GOES_ON.test(text.slice(Math.max(start(to), to - 40), to))) to = end(to + 1);
    return [from, to];
  }

  /** The words of the string `at` is in, the innermost. @param {number} at */
  function stringAt(at) {
    let from = 0, to = strings.length;
    while (from < to) {
      const half = (from + to) >> 1;
      if (strings[half].from <= at) from = half + 1;
      else to = half;
    }
    for (let i = from - 1; i >= Math.max(0, from - 40); i--) if (at <= strings[i].to) return strings[i];
  }

  /**
   * Whose address what stands at `at` travels with: the one it is written in, or the one asked by the call it is given to.
   * (No further: another call's address says nothing of this one.)
   * @param {number} at @returns {Whose}
   */
  function goes(at) {
    const { within, shut } = map(), string = coded(at) ? undefined : stringAt(at);
    let run = at;
    while (run > 0 && at - run < 400 && !/[\s"'`]/.test(text[run - 1])) run--;
    let said = whose(run, at) || (string ? whose(string.from, string.to) : "");
    for (let open = within[at]; !said && open >= 0; open = within[open]) {
      const before = bare.slice(Math.max(0, open - 60), open), end = Math.min(shut(open), open + NEAR);
      if (bare[open] === "{" && BLOCK.test(before)) break;
      let from = at, to = at;
      while (from > open + 1 && !(bare[from - 1] === "," && within[from - 1] === open)) from--;
      while (to < end && !(bare[to] === "," && within[to] === open)) to++;
      const call = bare[open] === "(" ? before.match(/[\w.]+$/)?.[0] ?? "" : "";
      said = whose(from, to) || whose(open - call.length, end);
      if (said || (call && !WRAPS.test(call)) || (bare[open] === "[" && !SENT.test(before))) return said;
      at = open;
    }
    return said || whose(...statement(at));
  }

  /** What the statement at `at` gives its value to. @param {number} at */
  const holder = (at) => text.slice(...statement(at)).match(/^\s*(?:(?:const|let|var|my|local)\s+)?\$?([A-Za-z_]\w*)\s*(?::[^=\n]*)?:?=(?!=)/)?.[1];

  /** Where each word stands in code. @type {Map<string, number[]> | undefined} */
  let words;
  /** @type {Map<string, Trail>} */
  const trails = new Map();
  /** What becomes of what a name holds. @param {string | undefined} name @returns {Trail} */
  function trail(name) {
    /** @type {Trail} */
    const found = (name && trails.get(name)) || { to: "", sends: false, kept: false };
    if (!name || trails.has(name)) return found;
    trails.set(name, found);
    if (!words) {
      words = new Map();
      for (const { 0: word, index } of bare.matchAll(/[A-Za-z_]\w*/g)) {
        const held = words.get(word);
        if (held) held.push(index);
        else words.set(word, [index]);
      }
    }
    for (const at of (words.get(name) ?? []).slice(0, 200)) {
      const before = bare.slice(Math.max(0, at - 60), at), then = bare.slice(at + name.length, at + name.length + 40), open = map().within[at];
      // (Made here, or given its options.)
      if (/^\s*(?::[^=\n]*)?:?=(?!=)|^\s*:(?!:)|^\s*(?:\[\s*\]|\.\w+)\s*=(?!=)|^\.(?:searchParams\.)?(?:set|append|add|Set|Add)\(/.test(then) || /\b(?:def|function|fn|func)\s+$/.test(before)) continue;
      if (/^\s*(?:\.(?!toString|Encode|to_string|copy|items|entries)\w|\[)/.test(then)) { found.kept = true; continue; }
      const short = /[{,]\s*$/.test(before) && /^\s*[,}]/.test(then) && /^(?:\w*[pP]arams|query|qs)$/.test(name);
      const joined = /[?&](?:["'`]\s*[+.]\s*|\$?\{)$/.test(text.slice(Math.max(0, at - 12), at));
      const held = open >= 0 && /(?:\.\.\.|\*\*)$/.test(before) ? group(open) : undefined;
      const beside = open >= 0 && bare[open] === "(" && /[(,]\s*[$&]?$/.test(before) && asks(open, at);
      const into = trail(holder(at));
      if (!SENT.test(before) && !short && !joined && !held?.sends && !beside && !into.sends) continue;
      found.sends = true;
      found.to = both(found.to, held?.sends ? held.to : (into.sends && into.to) || goes(at) || into.to);
    }
    return found;
  }

  /** Whether the call that opens at `open` is given, before `at`, what to ask: a path, an address or a series. @param {number} open @param {number} at */
  const asks = (open, at) => {
    const given = at - open < NEAR ? text.slice(open, at) : "";
    return /["'`](?:\/|https?:)/.test(given) || [...given.matchAll(/["'`/]([a-z\d_]+)["'`/]/g)].some(([, name]) => known(name));
  };

  /** What becomes of what stands in the brackets that open at `open`. @param {number} open @returns {Trail} */
  function group(open) {
    const before = bare.slice(Math.max(0, open - 100), open), out = map().within[open];
    if (FIELDS.test(before)) return { to: "", sends: false, kept: false };
    if (out >= 0 && /(?:\*\*|\.\.\.)$/.test(before)) return group(out);
    const returned = /(?:\breturn|=>)\s*\(?\s*$/.test(before) ? [...bare.slice(Math.max(0, open - NEAR), open).matchAll(FUNCTION)].pop() : undefined;
    const by = trail(returned ? returned[1] ?? returned[2] : before.match(/([A-Za-z_]\w*)\s*(?::[^=\n(){}]*)?:?=\s*(?:&|new\s+\w+\(|[\w.]+)?\s*$/)?.[1]);
    if (SENT.test(before)) return { ...by, to: goes(open) || by.to, sends: true };
    // (Handed to a function of the code's own beside what it asks: sent, but it may be more than options.)
    if (!by.sends && out >= 0 && bare[out] === "(" && /[(,]\s*$/.test(before) && asks(out, open)) return { to: goes(open) === "theirs" ? "theirs" : "unsaid", sends: true, kept: false };
    return by;
  }

  /** The API's options in the code, by their names then and now. @param {string[]} names @returns {Option[]} */
  function options(names) {
    /** @type {Option[]} */
    const found = [], any = names.join("|");
    for (const { 0: all, 1: name, 2: value, 3: first, 4: its = "", index } of text.matchAll(QUERY)) {
      if (!names.includes(name ?? first)) continue;
      const said = value ?? its, start = index + all.length - said.length, at = start - 1 - (name ?? first).length;
      // (`a ? from = 1 : 2` is no address.)
      if (name && coded(at) && !/[/$][^\s"'`]*$/.test(text.slice(Math.max(0, at - 200), at))) continue;
      const to = goes(at) || (first ? trail(holder(at)).to : "");
      // (`from=1&to=2` alone is a text's own.)
      const asked = name && (text[index] === "?" || /[?/]/.test(text.slice(stringAt(at)?.from ?? at - 200, at)));
      if (asked || to === "ours") found.push({ name: name ?? first, at, value: said, start, to: to || "unsaid", query: true });
    }
    // `{ from: 1 }`, `{"from": 1}`, `("from", 1)`, `dict(from=1)`, `{ from }`
    for (const { 0: all, 1: quote = "", 2: name, 3: sign, 4: value = "", index } of text.matchAll(new RegExp(`(?<![\\w.$-])(["']?)(${any})\\1(?![\\w"'])\\s*(=>|:(?![:=])|,|=(?![=>])|(?=[}\\]]))\\s*(?:["']([\\w-]*)["'])?`, "g"))) {
      if (quote ? !ending.has(index) : !coded(index)) continue;
      const { within } = map(), at = index + quote.length, item = { name, at, value, start: value ? index + all.lastIndexOf(value) : at + name.length };
      let open = within[index];
      if (open < 0) continue;
      const alone = sign === "," || !sign, short = alone && !quote && bare[open] === "{" && /[{,]\s*$/.test(bare.slice(Math.max(open, index - 40), index));
      if (alone && !short) {
        // `url.searchParams.set("from", 1)`, `[("from", 1)]`
        const before = bare.slice(Math.max(0, open - 80), open);
        if (!quote || sign !== "," || bare.slice(open + 1, index).trim()) continue;
        const [, its, inner] = before.match(/([A-Za-z_]\w*)((?:\.searchParams|\.query_pairs_mut\(\s*\))?)\.(?:set|append|add|Set|Add|append_pair)$/) ?? [];
        if (its) {
          const by = trail(its);
          if (inner || its === "searchParams" || by.sends || new RegExp(`\\b${its}\\s*:?=\\s*(?:new\\s+)?(?:URLSearchParams\\(|url\\.Values|[\\w.]+\\.(?:Query\\(|searchParams))`).test(bare)) found.push({ ...item, to: home(its) || by.to || goes(index) || "unsaid" });
          continue;
        }
        if ((open = within[open]) < 0) continue;
      } else if (sign === "=" ? !/\b(?:dict|list|\w+_query)$/.test(bare.slice(Math.max(0, open - 40), open)) : bare[open] !== "{" && !(sign === "=>" && bare[open] !== "{")) continue;
      const { to, sends, kept } = group(open);
      if (sends) found.push({ ...item, to: to || "unsaid", kept, short });
    }
    // `params["from"] = 1`, `params.from = 1`
    for (const { 1: its, 2: quote = "", 3: quoted, 4: plain, index } of text.matchAll(new RegExp(`(?<![\\w.])([A-Za-z_]\\w*)(?:\\[(["'])(${any})\\2\\]|\\.(${any}))\\s*=(?!=)`, "g"))) {
      const { to, sends, kept } = coded(index) ? trail(its) : { to: "", sends: false, kept: false };
      const name = quoted ?? plain, at = index + its.length + 1 + quote.length;
      if (sends) found.push({ name, at, value: "", start: at + name.length, to: /** @type {Whose} */ (to) || "unsaid", kept });
    }
    return found;
  }

  return { home, options };
}
