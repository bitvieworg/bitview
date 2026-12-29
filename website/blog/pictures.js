// @ts-check
// A post that opens on a picture, as scripts/blog.mjs writes it: all of it is in the HTML but its charts, if it has any. This
// draws them once one is near: nothing of theirs is asked for before.

/** How far below the screen a chart is asked for: half a screen, so that it's there when it's reached, yet never beside the opening picture. */
const NEAR = "50%";

/** The page, wired. */
export function pictures() {
  const charts = document.querySelectorAll("figure.chart");
  const near = new IntersectionObserver(async (seen) => {
    if (!seen.some((s) => s.isIntersecting)) return;
    near.disconnect();
    document.head.append(/** @type {HTMLTemplateElement} */ (document.getElementById("charts")).content);
    await (await import("/blog/blog.js")).article();
  }, { rootMargin: `${NEAR} 0px` });
  charts.forEach((chart) => near.observe(chart));
  delete document.documentElement.dataset.drawing;
}
