// @ts-check
/** Writes a page anew where it stands. */

/** Makes an element hold this HTML and touches only what differs: the scrolling, the focus, a word selected or a link under the finger stay. What a script of the page's writes into by itself (data-own) stays that script's.
 * @param {Element} stands @param {string} html */
export function renew(stands, html) {
  const made = /** @type {Element} */ (stands.cloneNode(false));
  made.innerHTML = html;
  match(stands, made);
}
/** @param {Element} stands @param {Element} made */
function match(stands, made) {
  const old = [...stands.childNodes], next = [...made.childNodes];
  if (old.length !== next.length || old.some((node, i) => node.nodeName !== next[i].nodeName)) return stands.replaceChildren(...next);
  old.forEach((node, i) => {
    const to = next[i];
    if (!(node instanceof Element) || !(to instanceof Element)) { if (node.nodeValue !== to.nodeValue) node.nodeValue = to.nodeValue; return; }
    if (node.hasAttribute("data-own") && to.hasAttribute("data-own")) return;
    for (const { name, value } of to.attributes) if (node.getAttribute(name) !== value) node.setAttribute(name, value);
    for (const name of node.getAttributeNames()) if (!to.hasAttribute(name)) node.removeAttribute(name);
    match(node, to);
  });
}
