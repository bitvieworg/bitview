// Which app opens Home: another of the round each day (UTC), for everybody. Whoever was here today begins after the last one they saw, kept in this browser alone. Come back to, the page begins as it did; loaded again on another day, with that day's app.
// (It stands before the page's first stylesheet and script, which would hold it up, and asks for the one light picture; the others' addresses lie in the template before it, where a browser asks for none. home-big.mjs puts both there.)
const kept = (key, where = "localStorage") => { try { return globalThis[where].getItem(key); } catch { return null; } }; // (Told to remember nothing, a browser throws.)
const today = Math.floor(Date.now() / 864e5), how = performance.getEntriesByType("navigation")[0]?.type, place = how !== "navigate" && JSON.parse(kept("home-place", "sessionStorage"));
const was = how === "back_forward" || +place?.day === today ? place : null;
document.documentElement.dataset.day = today; // (home.js keeps it: a page left open overnight was seen the day before)
const { opens, light } = (() => {
  const all = [...document.querySelector("#first").content.children], apps = all.map((it) => it.dataset.app), [day, last] = (kept("seen") ?? "").split(" ");
  // (A day goes one back, not on: it begins with what stood last the day before, not second.)
  const i = [apps.indexOf(was?.first), +day === today && apps.includes(last) ? (apps.indexOf(last) + 1) % apps.length : -1, apps.length - 1 - (today % apps.length)].find((i) => i >= 0);
  return { opens: apps[i], light: document.importNode(all[i], true) };
})();
const turned = (box) => { while (box.firstElementChild.dataset.app !== opens) box.append(box.firstElementChild); };
/** The stage, once it is read; and the words on it: unseen until then, or the swipe, laid out already, went along with the app it stood at. */
const begin = (stage) => {
  turned(stage);
  [...stage.children].forEach((it, i) => it.style.setProperty("--i", i));
  stage.firstElementChild.classList.add("front", "drawn");
  stage.querySelector(".pic").prepend(light);
  if (light.lastElementChild.complete) light.lastElementChild.classList.add("in"); // (it came before it stood in the page, which hears of the others)
};
const speak = (shows, under) => { turned(shows); shows.style.display = ""; under.classList.toggle("own", shows.firstElementChild.classList.contains("own")); };
