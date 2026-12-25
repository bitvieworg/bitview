// @ts-check
// The end of Home: all that isn't an app, in three short lists.
// scripts/home.mjs writes it into index.html, and takes from it which pages the sitemap has.

/** @typedef {[address: string, name: string]} Link */
/** @type {[title: string, links: Link[]][]} */
export const GROUPS = [
  ["Build with it", [["/studio/presets/", "Ready-made charts"], ["/api/", "API"], ["/brk/", "Research kit"], ["/dev/", "Developers"], ["https://github.com/bitvieworg/bitview", "Code"], ["/mcp", "AI assistants"], ["/self-host/", "Run your own"]]],
  ["About", [["/about/", "Who makes it"], ["/sponsors/", "Sponsors"], ["/support/", "Support"], ["https://x.com/_bitview_", "Follow on X"]]],
  ["This site", [["/privacy/", "Privacy"], ["/terms/", "Terms"], ["/changes/", "Changes"], ["/benchmarks/", "Benchmarks"], ["/logs/", "Server log"], ["https://stats.bitview.space/", "Traffic"]]],
];

export const foot = () => `<nav class="ends" aria-label="About Bitview">${GROUPS.map(([title, links]) => `<div><h2>${title}</h2><ul>${links.map(([address, name]) => `<li><a href="${address}">${name}</a></li>`).join("")}</ul></div>`).join("")}</nav>`;
