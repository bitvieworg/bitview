// @ts-check
// The page's start: the words and numbers, and the glass, live on the graphics chip where the browser gives a page one, else filmed.
import "./below.js";
import { gpu } from "./chip.js";

const film = () => import("./film.js");
gpu ? import("./hourglass.js").catch((error) => (console.error(error), film())) : film();
