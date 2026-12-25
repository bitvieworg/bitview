// @ts-check
// The end of Home: all that isn't an app, in three short lists.
// scripts/home.mjs writes it into index.html, and takes from it which pages the sitemap has.

/** @typedef {[address: string, name: string]} Link */
/** @type {[title: string, links: Link[]][]} */
export const GROUPS = [
  ["Build with it", [["/studio/presets/", "Ready-made charts"], ["/api/", "API"], ["/brk/", "Research kit"], ["/dev/", "Developers"], ["https://github.com/bitvieworg/bitview", "Code"], ["/mcp", "AI assistants"], ["/self-host/", "Run your own"], ["/changes/", "Changes"], ["/logs/", "Server log"]]],
  ["About", [["/about/", "Who makes it"], ["/sponsors/", "Sponsors"], ["/support/", "Support"], ["https://x.com/_bitview_", "Follow on X"]]],
  ["bitview.space", [["https://stats.bitview.space/", "Status"], ["/privacy/", "Privacy"], ["/terms/", "Terms"], ["/benchmarks/", "Benchmarks"]]],
];

export const foot = () => `<nav class="ends" aria-label="About Bitview">${GROUPS.map(([title, links]) => `<div><h2>${title}</h2><ul>${links.map(([address, name]) => `<li><a href="${address}">${name}</a></li>`).join("")}</ul></div>`).join("")}</nav>`;
