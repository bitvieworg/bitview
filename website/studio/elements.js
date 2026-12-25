// @ts-check
// An element found by its id, a text made safe as HTML, a field told from a button: what every module needs, the first
// screen's too, so it imports nothing.

/** @type {(id: string) => any} */
export const $ = (id) => document.getElementById(id);
export const escapeHtml = (/** @type {unknown} */ text) => String(text).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
export const typing = (/** @type {any} */ target) => (target instanceof HTMLInputElement && !["checkbox", "radio", "button"].includes(target.type)) || target instanceof HTMLTextAreaElement || target?.isContentEditable;
/** The rest's modules, all asked for in one trip, before what imports it is run (the second time there's none left). */
export const restFiles = () => document.head.append(/** @type {HTMLTemplateElement} */ ($("rest-files")).content);
