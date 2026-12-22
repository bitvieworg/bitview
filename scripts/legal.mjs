// Terms and Privacy, kept in step with themselves: each clause's legal text and its plain sentence sit side by side in the
// page, once, and what follows from them is written into it here: the numbers, the contents, and what changed since the
// page bitview.space serves (origin/prod's), clause by clause, each marked where it stands. home.mjs runs it.
//
// To change a clause: change its legal text and its plain sentence in website/<page>/index.html, and the date at the top
// to the day it will be published; run bun scripts/home.mjs; say what changed in the line it asks for; run it again. It
// fails, and names the clause, while a legal text changed and its plain sentence didn't, a line is unsaid, or the date is
// the published page's. If the day slips, change the date at the top and run it: every mention of that day follows.

export const LEGAL = ["terms", "privacy"];

/** HTML as words. @param {string} html */
const words = (html) => html.replace(/<\/(?:p|li)>/g, " ").replace(/<[^>]+>/g, "").replace(/\s+/g, " ").trim();
const CLAUSE = /<article>[\s\S]*?<\/article>/g;
const CHANGES = /(<!-- what changed -->\n)([\s\S]*?)( *<!-- \/what changed -->)/;
const CONTENTS = /(<!-- contents -->\n)[\s\S]*?( *<!-- \/contents -->)/;

/**
 * A page read: its date, and its sections with their clauses (`read`: the date its plain sentence was last read against
 * its legal text and kept as it is; `mark`: "Changed January 5", "New January 5").
 * @typedef {{ plain: string, legal: string, read?: string, mark?: string }} Clause
 * @typedef {{ id: string, number: number, title: string, clauses: Clause[] }} Section
 * @param {string} page @returns {{ date: string, sections: Section[] }}
 */
function parse(page) {
  const date = /Last updated <time>([^<]+)<\/time>/.exec(page)?.[1] ?? "";
  // (The opening, before the first numbered section, is 0.)
  const found = [...page.matchAll(/<section id="([^"]+)">([\s\S]*?)<\/section>/g)], first = found[0]?.[1] === "opening" ? 0 : 1;
  return { date, sections: found.map(([, id, html], i) => ({
    id, number: first + i, title: words(/<h2[^>]*>([\s\S]*?)<\/h2>/.exec(html)?.[1] ?? ""),
    clauses: [...html.matchAll(CLAUSE)].map(([clause]) => ({
      plain: words(/<span class="plain"[^>]*>([\s\S]*?)<\/span>/.exec(clause)?.[1] ?? ""),
      legal: words(/<div class="words">([\s\S]*?)<\/div>/.exec(clause)?.[1] ?? ""),
      read: /data-read="([^"]*)"/.exec(clause)?.[1],
      mark: /<small>([^<]*)<\/small>/.exec(clause)?.[1],
    })),
  })) };
}

/** Two texts as pieces, [kind, words]: "" in both, "del" only before, "ins" only now; `same`, how much they share, 0 to 1.
 * @param {string} before @param {string} now */
function diff(before, now) {
  const a = before.split(" "), b = now.split(" "), L = Array.from({ length: a.length + 1 }, () => new Uint16Array(b.length + 1));
  for (let i = a.length; i--; ) for (let j = b.length; j--; ) L[i][j] = a[i] === b[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  /** @type {[string, string[]][]} */
  const pieces = [];
  const add = (/** @type {string} */ kind, /** @type {string} */ word) => { const last = pieces.at(-1); last?.[0] === kind ? last[1].push(word) : pieces.push([kind, [word]]); };
  for (let i = 0, j = 0; i < a.length || j < b.length; )
    if (i < a.length && a[i] === b[j]) add("", a[i++]), j++;
    else if (j === b.length || (i < a.length && L[i + 1][j] >= L[i][j + 1])) add("del", a[i++]);
    else add("ins", b[j++]);
  return { pieces, same: L[0][0] / Math.max(a.length, b.length) };
}

/** What a section's clauses were and are, those that differ: each with the clause now (none: it's gone).
 * @param {Clause[]} was @param {Clause[]} now */
function compare(was, now) {
  const left = was.filter((old) => !now.some(({ legal }) => legal === old.legal));
  /** @type {{ clause?: Clause, old?: Clause, pieces: [string, string[]][] }[]} */
  const pairs = [];
  for (const clause of now) {
    if (was.some(({ legal }) => legal === clause.legal)) continue;
    // (Its old self: the one left that shares the most words with it, if over a third.)
    const [best] = left.map((old) => ({ old, ...diff(old.legal, clause.legal) })).filter(({ same }) => same > 0.35).sort((a, b) => b.same - a.same);
    if (best) left.splice(left.indexOf(best.old), 1);
    pairs.push({ clause, old: best?.old, pieces: best?.pieces ?? [["ins", clause.legal.split(" ")]] });
  }
  for (const old of left) pairs.push({ old, pieces: [["del", old.legal.split(" ")]] });
  return pairs;
}

/** A page's versions under "What changed", the newest first. @param {string} page */
const versionsOf = (page) => (CHANGES.exec(page)?.[2] ?? "").split(/^(?= *<h3>)/m).filter(Boolean);
/** Every legal text, in order. @param {Section[]} sections */
const legalOf = (sections) => JSON.stringify(sections.map(({ clauses }) => clauses.map(({ legal }) => legal)));

/** One side of a section's change: the words it had (without "ins") or has (without "del").
 * @param {ReturnType<typeof compare>} pairs @param {"del" | "ins"} without */
const side = (pairs, without) =>
  pairs.map(({ pieces }) => pieces.filter(([kind]) => kind !== without).map(([kind, run]) => (kind ? `<${kind}>${run.join(" ")}</${kind}>` : run.join(" "))).join(" "))
    .filter(Boolean).map((text) => `<p>${text}</p>`).join("") || "<p>Not there.</p>";

/** A version in "What changed": its date, and a line a section, which opens the text before and now.
 * @param {string} date @param {{ section: Section, say: string, pairs: ReturnType<typeof compare> }[]} rows */
export const version = (date, rows) => `        <h3>On ${date}</h3>
${rows.map(({ section: { id, number }, say, pairs }) => `        <details data-of="${id}">
          <summary><span class="n">${number}</span> <span class="plain">${say}</span></summary>
          <div class="pair">
            <div><h4>Before</h4>${side(pairs, "ins")}</div>
            <div><h4>Now</h4>${side(pairs, "del")}</div>
          </div>
        </details>
`).join("")}`;

/**
 * A page with what follows from its clauses written as it is now, and what stops it.
 * @param {string} name @param {string} page @param {string} published the page bitview.space serves
 * @returns {{ page: string, problems: string[] }}
 */
export function withLegal(name, page, published) {
  const was = parse(published), day = (/** @type {string} */ date) => date.replace(/, \d+$/, "");
  // (The newest version listed isn't published yet: it is of the date at the top, wherever its day is named.)
  const { date } = parse(page), newest = /<h3>On ([^<]+)</.exec(versionsOf(page)[0] ?? "")?.[1], pending = newest !== was.date;
  if (newest && pending && newest !== date)
    page = page.replace(`<h3>On ${newest}<`, `<h3>On ${date}<`).replaceAll(`data-read="${newest}"`, `data-read="${date}"`).replaceAll(` ${day(newest)}</small>`, ` ${day(date)}</small>`);
  const { sections } = parse(page), said = new Set(was.sections.flatMap(({ clauses }) => clauses.map(({ plain }) => plain)));
  /** @type {string[]} */
  const problems = [];
  /** @type {Map<Clause, string>} */
  const marks = new Map();
  for (const { id, clauses } of sections)
    if (!clauses.length || clauses.some(({ plain, legal }) => !plain || !legal)) problems.push(`${id}: a clause without its plain sentence (.plain) or its legal text (.words), or no clause`);
  if (!CONTENTS.test(page) || !CHANGES.test(page)) return { page, problems: [...problems, "needs its contents and what changed markers"] };

  let versions = versionsOf(page);
  // (A published page with no clauses is the one from before the plain sentences: what changed since it is as committed.)
  const comparable = was.sections.length > 0, again = comparable && date !== was.date;
  if (again) {
    // (The lines already said for the version being made.)
    const past = versionsOf(published), draft = pending ? versions[0] : "";
    const ids = [...new Set([...sections, ...was.sections].map(({ id }) => id))], of = (/** @type {Section[]} */ list, /** @type {string} */ id) => list.find((section) => section.id === id);
    const rows = ids.flatMap((id) => {
      const now = of(sections, id), old = of(was.sections, id), section = /** @type {Section} */ (now ?? old), pairs = compare(old?.clauses ?? [], now?.clauses ?? []);
      if (!pairs.length) return [];
      for (const { clause, old } of pairs) {
        if (!clause) continue;
        marks.set(clause, `${old ? "Changed" : "New"} ${day(date)}`);
        // (Any published sentence: a clause rewritten whole, or moved, has no old self here.)
        if (said.has(clause.plain) && clause.read !== date)
          problems.push(`${section.number} ${section.title}: a legal text changed and its plain sentence didn't. Read both: rewrite the sentence, or, if it still holds, give it data-read="${date}".\n      plain: ${clause.plain}\n      legal: ${clause.legal}`);
      }
      const say = new RegExp(`<details data-of="${id}">[\\s\\S]*?<span class="plain">([^<]*)</span>`).exec(draft)?.[1] ?? "";
      if (!say) problems.push(`${section.number} ${section.title} changed: say how, in a line of plain words, in its empty .plain under "What changed"`);
      return [{ section, say, pairs }];
    });
    if (!rows.length) problems.push(`dated ${date}, and no clause changed since ${was.date}`);
    // (Three versions, the newest first: every older one is in the page's public history.)
    versions = [version(date, rows), ...past].slice(0, 3);
    // (A clause left as it was keeps its mark while the version that made it is listed.)
    for (const clause of sections.flatMap(({ clauses }) => clauses)) {
      const mark = was.sections.flatMap(({ clauses }) => clauses).find(({ legal }) => legal === clause.legal)?.mark;
      if (mark && versions.some((listed) => listed.includes(`<h3>On ${mark.replace(/^\w+ /, "")},`))) marks.set(clause, mark);
    }
  } else if (comparable && legalOf(sections) !== legalOf(was.sections)) problems.push(`its legal text isn't the published one, and its date is, ${date}: give it the day this will be published`);

  const contents = [...sections.filter(({ number }) => number), { id: "what-changed", number: "", title: "What changed" }]
    .map(({ id, number, title }) => `          <li><a href="#${id}"><span>${number}</span>${title}</a></li>\n`).join("");
  let at = -1;
  const now = page
    .replace(/<section id="([^"]+)">[\s\S]*?<\/section>/g, (html) => {
      const { number, clauses } = sections[++at];
      let k = 0;
      return html.replace(CLAUSE, (article) => {
        const mark = marks.get(clauses[k++]);
        const numbered = article.replace(/<h2 data-n="[^"]*"/, `<h2 data-n="${number}"`).replace(/<span class="n">[^<]*</g, `<span class="n">${number && `${number}.${k}`}<`);
        return again ? numbered.replace(/\n *<small>[^<]*<\/small>/, "").replace(/( *)<\/summary>/, (end, indent) => (mark ? `${indent}  <small>${mark}</small>\n${end}` : end)) : numbered;
      });
    })
    .replace(CONTENTS, (_, open, close) => `${open}${contents}${close}`)
    .replace(CHANGES, (_, open, __, close) => `${open}${versions.join("")}${close}`);
  return { page: now, problems };
}
