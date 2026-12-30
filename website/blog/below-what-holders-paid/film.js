// @ts-check
// Bitcoin's price is a light, and the sea stands where the average price is that people paid for their bitcoin (the realized price). First the rule, with the prices of the post's day, December 29, 2026: the light is under the water. Then the first time, 2011, with a stopwatch: down, 150 days, up. From there the eye draws back: the water's edge is the line of a chart, the dive just seen is its first dip, and the light draws the other five up to the post's day, a sky for each.
// Heights are the price over the average, on a log scale. The stopwatch counts the days that closed below: the few above in between are left out. What a picture shows depends on its second alone, how sharp its sea is on the device.
const END = 18.8, SINK = 4.1, BACK = 6.92, START = 7.6, IN = 8, OUT = 10, LINE = 10.2, FROM = 11.9, METRES = 30, DEEP = 12, BASE = 440; // (SINK: down to today's light; BACK: back in time from there; START: 2011; IN, OUT: its dive; LINE: the eye draws back; FROM: the light draws the years. METRES: how far the price goes today when it moves by a factor of e, DEEP: and in 2011. BASE: where the water's edge stands in the chart)
const clamp = (/** @type {number} */ x) => Math.max(0, Math.min(1, x)), mix = (/** @type {number} */ a, /** @type {number} */ b, /** @type {number} */ x) => a + (b - a) * x, part = (/** @type {number} */ t, /** @type {number} */ a, /** @type {number} */ b) => clamp((t - a) / (b - a)), ease = (/** @type {number} */ x) => x * x * (3 - 2 * x);

/** What happens when: the dives, the day and the height at each second. @param {string[]} dates @param {number[]} paid @param {number[]} close */
function plan(dates, paid, close) {
  const NOW = dates.length - 1, SINCE = dates.indexOf("2011-07-10"), R = close.map((p, i) => p && paid[i] ? Math.log(p / paid[i]) : 0);
  if (R[NOW] >= 0) throw new Error("the price of December 29 isn't under the average");
  /** Days that closed below, dips less than two months apart as one. @type {{ below: number[] }[]} */ const six = [];
  for (let i = SINCE; i <= NOW; i++) if (R[i] < 0) { const last = six.at(-1); last && i - (last.below.at(-1) ?? 0) - 1 < 60 ? last.below.push(i) : six.push({ below: [i] }); }
  if (six.map((d) => dates[d.below[0]].slice(0, 4)).join() !== "2011,2014,2018,2020,2022,2026") throw new Error("not the sixth time");
  const dive = six[0].below, first = (dive.at(-1) ?? 0) + 1, EACH = (OUT - IN) / dive.length;
  /** The light's way from the first dive to today: quick from dip to dip, slow through each, and a moment's rest while its number lands. */ const way = [[FROM, first + 24]], /** @type {number[]} */ lands = [FROM - .1];
  for (const { below } of six.slice(1)) { const [t, d] = way[way.length - 1], end = below === six[5].below ? NOW : (below.at(-1) ?? 0) + 6, on = t + Math.max(.26, (below[0] - d) / 2700), off = on + .26; way.push([on, below[0]], [off, end]); lands.push(off - .04); if (end < NOW) way.push([off + .3, end + 6]); }
  const DONE = way[way.length - 1][0], LAST = way[way.length - 2][0];
  if (END - DONE < 2) throw new Error("no time left to read the end");
  /** How far the line is drawn: a day. */ const drawn = (/** @type {number} */ t) => { if (t < FROM) return first + 24 * part(t, OUT, FROM); let s = 0, all = 0; for (let j = -4; j <= 4; j++) { const u = t + j * .02, i = Math.max(1, way.findIndex(([v]) => v >= u)), [a, b] = u >= DONE ? [way[way.length - 1], way[way.length - 1]] : [way[i - 1], way[i]]; s += (5 - Math.abs(j)) * mix(a[1], b[1], a === b ? 1 : part(u, a[0], b[0])); all += 5 - Math.abs(j); } return t >= DONE + .1 ? NOW : s / all; };
  /** The chart is there: the water's edge is its line. */ const flat = (/** @type {number} */ t) => ease(part(t, LINE - .1, FROM - .25));
  const near = (/** @type {number} */ d, /** @type {number} */ wide, of = (/** @type {number} */ i) => R[Math.max(0, Math.min(NOW, i))]) => { let s = 0, all = 0; for (let i = -Math.ceil(wide * 2.5); i <= wide * 2.5; i++) { const k = Math.exp(-i * i / 2 / wide / wide), f = Math.floor(d + i); s += k * mix(of(f), of(f + 1), d + i - f); all += k; } return s / all; };
  /** A dive's days below one after another, and the days before and after it. */ const deep = (/** @type {number[]} */ b) => (/** @type {number} */ i) => R[Math.min(NOW, i < 0 ? b[0] + i : i < b.length ? b[i] : (b.at(-1) ?? 0) + i - b.length + 1)];
  const TODAY = R[NOW] * METRES;
  /** Metres over the sea: a few days' mean, so that a head could follow it. */
  const exact = (/** @type {number} */ t) => {
    if (t < START) { const x = ease(part(t, BACK, START)); return mix(TODAY, near(SINCE, 5) * DEEP, x) + 7 * Math.sin(Math.PI * x); }
    if (t < IN) return near(mix(SINCE, dive[0], ease(part(t, START, IN))), 4) * DEEP;
    if (t < OUT) return DEEP * near((t - IN) / EACH, 4, deep(dive));
    return mix(near(drawn(Math.min(t, FROM)), 3) * DEEP, TODAY, ease(part(t, FROM, FROM + 1)));
  };
  /** The eye comes down to the water's edge. */ const edgeways = (/** @type {number} */ t) => ease(part(t, LINE - .1, LINE + .25));
  const fine = Float32Array.from({ length: END * 480 + 2 }, (_, i) => exact(i / 480)), height = (/** @type {number} */ t) => { const x = Math.max(0, Math.min(END, t)) * 480, i = Math.floor(x); return mix(fine[i], fine[i + 1], x - i); };
  /** Which of the six skies: one for each dive. */ const hour = (/** @type {number} */ t) => t < START ? 5 + ease(part(t, BACK, START)) : 6 + 5 * part(t, FROM, DONE);
  /** Today, the film's first and last picture: the eye draws back a little. */ const rest = (/** @type {number} */ t) => Math.max(1 - ease(part(t, BACK - .2, BACK + .3)), ease(part(t, LINE, FROM)));
  /** The eye is half in the water: the film's first picture, and from the end of the dive on. */ const half = (/** @type {number} */ t) => Math.max(1 - ease(part(t, SINK, SINK + 1)), ease(part(t, OUT + .05, LINE + .35)));
  /** How high the eye beside it is: a little over it in the air, under it in the water, so that it stands against the light. */
  const eye = (/** @type {number} */ t) => { let s = 0; for (let i = -4; i <= 4; i++) { const y = height(Math.max(0, Math.min(END, t + i * .02))); s += y + mix(.5, -3.1, ease(clamp(.35 - y / 1.4))); } return mix(mix(s / 9 - 1.6 * rest(t), -.04, half(t)), 0, edgeways(t)); };
  /** Each time through the surface. @returns {{ t: number, up: boolean }[]} */ const passes = (/** @type {(t: number) => number} */ of) => { const all = []; for (let k = 1, was = of(0); k <= END * 120; k++) { const y = of(k / 120); if ((y < -.06) !== (was < -.06)) all.push({ t: k / 120, up: y >= -.06 }); was = y; } return all; };
  /** The eye's, and the price's own. */ const through = passes(eye), splashes = passes(height);
  /** When it goes in: the words go by it. */ const into = splashes.find((x) => !x.up && x.t > IN - .25)?.t ?? IN;
  /** The stopwatch: its days below so far. */ const days = (/** @type {number} */ t) => Math.max(1, Math.min(dive.length, Math.floor((t - IN) / EACH) + 1));
  return { NOW, SINCE, R, six, DONE, LAST, drawn, lands, near, height, eye, rest, half, flat, edgeways, hour, through, splashes, into, days };
}

/** @param {OffscreenCanvasRenderingContext2D | CanvasRenderingContext2D} c four wide and five high @param {(id: string) => Promise<number[]>} read a served series by day, from 2009 */
export async function film(c, read) {
  const W = 1080, H = 1350, FACE = "Strong, Arial, sans-serif", WATER = "#8df0ff", DAY = "2026-12-29", LAST_DAY = (Date.parse(DAY) - Date.parse("2009-01-01")) / 864e5;
  const dates = Array.from({ length: LAST_DAY + 1 }, (_, i) => new Date(Date.parse("2009-01-01") + i * 864e5).toJSON().slice(0, 10));
  const [paid, close] = (await Promise.all(["realized_price", "price_close"].map(read))).map((all) => all.slice(0, LAST_DAY + 1).map(Number));
  await new FontFace("Strong", "url(/assets/home/fonts/strong.woff2)").load().then((face) => /** @type {any} */ (globalThis.document ?? self).fonts.add(face), reportError);
  let sea = ocean();
  if (!sea) return null;
  const { NOW, SINCE, R, six, DONE, LAST, drawn, lands, near, height, eye, rest, half, flat, edgeways, hour, through, splashes, into, days } = plan(dates, paid, close), dice = (/** @type {number} */ i, /** @type {number} */ n) => { const v = Math.sin(i * 127.1 + n * 311.7) * 43758.5453; return v - Math.floor(v); };
  const soft = (/** @type {(t: number) => number} */ f, /** @type {number} */ t, /** @type {number} */ w) => { let s = 0; for (let i = -5; i <= 5; i++) s += f(t + i * w / 5); return s / 11; };
  /** Up to the light under water, a little down to the sea from over it. */ const tilt = (/** @type {number} */ t) => { const y = eye(t); return y < 0 ? (.36 - .05 * rest(t)) * ease(clamp(-y / 2)) : -.10 - .14 * ease(clamp(y / 30)); }, SPEED = 14, SEEN = H / 1.7;
  /** Which way the eye looks: at the chart so that the water's edge stands at BASE. */ const pitch = (/** @type {number} */ t) => mix(soft(tilt, t, .2), -Math.atan((H / 2 - BASE) / SEEN), flat(t));
  /** The price's way behind it, a point each quarter metre. */ const trail = (/** @type {number} */ t) => { const to = Math.min(t, LINE), data = new Float32Array(512); for (let i = 0; i < 512; i++) { const u = to - i / 4 / SPEED; data[i] = u >= START - .05 ? height(u) : -999; } data[0] = height(t); return data; };
  /** The six skies: overhead, at the horizon, the sun's own colour, how high and how far right it stands, how many clouds. */
  const SKIES = [[[.13, .30, .56], [1, .70, .44], [1, .72, .42], .40, .34, .5], [[.04, .27, .66], [.66, .86, .96], [1, .97, .9], .95, .48, .28], [[.30, .38, .47], [.74, .78, .80], [.95, .95, .92], .62, -.25, .95], [[.20, .26, .52], [1, .62, .58], [1, .70, .66], .26, .42, .6], [[.09, .12, .34], [1, .42, .20], [1, .52, .26], .20, -.30, .55], [[.05, .33, .70], [.80, .90, .92], [1, .93, .80], .85, .30, .35]];
  const heaven = (/** @type {number} */ at) => { const i = Math.floor(at), x = at - i, [p, q] = [SKIES[i % 6], SKIES[(i + 1) % 6]], m = (/** @type {number} */ j) => /** @type {any} */ (Array.isArray(p[j]) ? p[j].map((v, l) => mix(v, /** @type {any} */ (q[j])[l], x)) : mix(/** @type {number} */ (p[j]), /** @type {number} */ (q[j]), x)), up = m(3), right = m(4), long = Math.hypot(up, right, 1); return { zenith: m(0), horizon: m(1), tint: m(2), cover: m(5), sun: [right / long, up / long, 1 / long], hour: at }; };
  const dollars = (/** @type {number[]} */ of) => "$" + Math.round(of[of.length - 1]).toLocaleString("en-US");
  /** How far off the light is: further the higher it flies. */ const away = (/** @type {number} */ t) => 6.4 + 3 * rest(t) - 4.4 * half(t) + .3 * Math.max(0, soft(height, t, .1) - 1);
  /** The line is there; the light is its point. */ const chart = (/** @type {number} */ t) => ease(part(t, LINE + .1, LINE + .45));
  const draw = (/** @type {number} */ t) => {
    const k = c.canvas.width / W, y = eye(t), a = t / END * 2 * Math.PI, speed = (eye(Math.min(END, t + .02)) - eye(Math.max(0, t - .02))) / .04;
    c.setTransform(k, 0, 0, k, 0, 0); c.shadowBlur = 0;
      let foam = 0, since = 9, wet = 0, dry = 9, seed = 0; for (const [j, x] of through.entries()) { const u = t - x.t; if (u < 0) continue; if (x.up) { wet = Math.max(wet * Math.exp(-u), Math.exp(-u * 2.6)); dry = u; seed = j; } else { foam = Math.exp(-u * 3.8); since = u; wet = 0; } }
      const now = { calm: mix(1 - .9 * half(t), .012, edgeways(t)), level: 1 - edgeways(t), dusk: flat(t), h: eye(t), price: height(t), off: away(t), fade: mix(.004, .045, rest(t)), trail: trail(t), shown: part(t, START - .1, START + .1) * (1 - part(t, LINE + .1, LINE + .45)), lamp: 1 - chart(t), a: t / END * 2 * Math.PI, pitch: pitch(t), foam: foam * (1 - chart(t)), since, wet, dry, seed, ...heaven(hour(t)) };
      // (A graphics card that dropped the sea, as for a tab left for long, is asked for another.)
      const seen = sea?.(now) ?? (sea = ocean())?.(now); if (seen) c.drawImage(seen, 0, 0, W, H);
    c.globalAlpha = 1; c.lineCap = "round";
    // Specks in the water, and bubbles: how fast it goes shows on them.
    if (y < -.3) {
      const dark = Math.exp(y * .045), in_ = part(-y, .3, 1.2);
      for (let i = 0; i < 240; i++) { const z = .8 + 6 * dice(i, 1), up = (((dice(i, 2) * 8 - y * 1.15) % 8) + 8) % 8 - 4, x = W / 2 + (dice(i, 3) - .5) * 9 / z * 800 + 12 * Math.sin(a * 3 + i), py = H / 2 - up / z * 800, long = Math.min(120, Math.abs(speed) * .0085 / z * 800); c.strokeStyle = `rgba(205,250,245,${.42 * dark * in_ * clamp(1.7 / z)})`; c.lineWidth = Math.max(1.1, 4.2 / z); c.beginPath(); c.moveTo(x, py - long / 2); c.lineTo(x, py + long / 2 + .1); c.stroke(); }
      const last = through.findLast((x) => x.t <= t && !x.up)?.t ?? -9, burst = t - last;
      for (let i = 0; i < 70; i++) {
        const quick = i < 46; if (quick && burst > 1.1) continue; const l = quick ? burst * (.8 + 1.3 * dice(i, 5)) - .25 * dice(i, 4) : (t / END * (6 + Math.floor(5 * dice(i, 5))) + dice(i, 6)) % 1; if (l < 0 || l > 1) continue;
        const r = quick ? 3 + 26 * dice(i, 9) ** 4 : 2.5 + 12 * dice(i, 9) ** 3, x = W / 2 + (dice(i, 8) - .5) * (quick ? 1150 : 900) + (6 + r) * Math.sin(l * 11 + i), py = quick ? mix(H * (1.02 - .55 * dice(i, 11)), -80, l) : mix(H + 40, -60, l), al = (quick ? .75 * (1 - l) : .5) * (.25 + .75 * dark) * in_;
        c.save(); c.translate(x, py); c.scale(1.12, .92 + .1 * Math.sin(l * 30 + i)); const g = c.createRadialGradient(-r * .1, r * .15, r * .3, 0, 0, r); g.addColorStop(0, `rgba(190,245,245,${al * .06})`); g.addColorStop(.8, `rgba(200,250,250,${al * .22})`); g.addColorStop(1, `rgba(235,255,255,${al * .85})`); c.fillStyle = g; c.beginPath(); c.arc(0, 0, r, 0, 7); c.fill(); c.fillStyle = `rgba(255,255,255,${al})`; c.beginPath(); c.ellipse(-r * .3, -r * .45, r * .26, r * .14, -.5, 0, 7); c.fill(); c.restore();
      }
    }
    // Spray where the price breaks the water, seen from over it.
    for (const x of splashes) {
      const u = t - x.t, up = pitch(t), off = away(t), ahead = off * Math.cos(up) + -y * Math.sin(up), px = W / 2 + off * .148 / ahead * H / 1.7, sea = H / 2 - (-y * Math.cos(up) - off * Math.sin(up)) / ahead * H / 1.7; if (u < 0 || u > .75 || y < .1 || ahead < 1) continue;
      const m = Math.round(x.t * 120); for (let i = 0; i < 150; i++) { const lean = dice(i, m + 2) - .5, v = (330 + 900 * dice(i, m + 3) ** 1.7) * (1 - 1.1 * Math.abs(lean)), at = (/** @type {number} */ w) => [px + lean * (60 + 700 * w), sea - v * w + 1500 * w * w], [ax, ay] = at(u), [bx, by] = at(Math.max(0, u - .02)); if (ay > sea + 30) continue; c.strokeStyle = `rgba(240,250,252,${.9 * (1 - u / .75) ** .8})`; c.lineWidth = 1.4 + 7 * dice(i, m + 7) ** 3; c.beginPath(); c.moveTo(bx, by); c.lineTo(ax, ay); c.stroke(); }
    }
    const say = (/** @type {string} */ text, /** @type {number} */ size, /** @type {number} */ x, /** @type {number} */ py, ink = "#fff") => { c.font = `${size}px ${FACE}`; if (x + c.measureText(text).width > W) throw new Error(`"${text}" runs out of the picture`); c.fillStyle = ink; c.shadowColor = "#00202ecc"; c.shadowBlur = 30 * k; c.fillText(text, x, py); c.fillText(text, x, py); c.shadowBlur = 0; }, fit = (/** @type {string} */ text, /** @type {number} */ wide) => { c.font = `100px ${FACE}`; return 100 * wide / c.measureText(text).width; };
    // One thing at a time. The rule: the water is what people paid, the light is today.
    c.textAlign = "left"; const rule = 1 - ease(part(t, SINK, SINK + .3)), today = rule * ease(part(t, 1.2, 1.45)), under = ease(part(t, SINK + .35, SINK + .6)) * (1 - ease(part(t, BACK, BACK + .25)));
    if (rule) { c.globalAlpha = rule; say("On average, people paid", fit("On average, people paid", 988), 44, 352); const line = `${dollars(paid)} for their bitcoin.`; say(line, fit(line, 988), 44, 460); }
    if (today) { const line = `On Dec 29 it cost ${dollars(close)}.`; c.globalAlpha = today; say(line, fit(line, 988), 44, 1090); }
    if (under) { c.globalAlpha = under; const size = fit("It's under", 988); say("It's under", size, 40, 1096 - size); say("water.", size, 40, 1096); }
    // The first dive and its stopwatch, from the plunge on; its number then goes to the head of the row.
    const all = chart(t), DAYS = 210, ROW = 712, LEAVE = lands[0] - .5, go = ease(part(t, LEAVE, lands[0]));
    const away_ = 1 - ease(part(t, LEAVE, LEAVE + .2)), words = away_ * ease(part(t, BACK + .2, BACK + .4)), watch = part(t, into + .1, into + .25);
    if (t > BACK && words) { c.globalAlpha = words; say("First time under: 2011", 84, 44, 920); }
    if (watch && go < 1) { c.globalAlpha = away_ * watch; if (away_) { c.font = `${DAYS}px ${FACE}`; const x = 38 + c.measureText(`${days(t)} `).width; say(`day${days(t) > 1 ? "s" : ""}`, DAYS, x, 1096); } c.globalAlpha = watch; if (!go) say(String(days(t)), DAYS, 38, 1096); }
    // All six as one line: the eye draws back from the first, the light draws the others.
    if (all) {
      const now = drawn(t), tip = now === NOW ? R[NOW] : near(now, 3 + 3 * part(t, FROM, FROM + .3)), out = ease(part(t, LINE, FROM)), wide = 20 * (962 / (NOW - SINCE) / 20) ** out, tall = DEEP / away(LINE + .1) * SEEN * (185 / (DEEP / away(LINE + .1) * SEEN)) ** ease(part(t, LINE, LINE + 1.1)), edge = H / 2 + Math.tan(pitch(t)) * SEEN, lit = mix(W / 2 + .148 * SEEN, 44 + (now - SINCE) * 962 / (NOW - SINCE), out);
      const X = (/** @type {number} */ d) => lit + (d - now) * wide, Y = (/** @type {number} */ v) => edge - v * tall, line = new Path2D(); for (let i = SINCE; i < now; i++) line.lineTo(X(i), Y(R[i])); line.lineTo(X(now), Y(tip)); const deep = new Path2D(line); deep.lineTo(X(now), edge); deep.lineTo(X(SINCE), edge);
      c.globalAlpha = all;
      c.lineJoin = "round"; c.strokeStyle = WATER; c.lineWidth = 7; c.beginPath(); c.moveTo(0, edge); c.lineTo(W, edge); c.stroke();
      c.strokeStyle = "#fff"; c.lineWidth = 8; c.save(); c.beginPath(); c.rect(0, 0, W, edge - 3); c.clip(); c.stroke(line); c.restore();
      c.save(); c.beginPath(); c.rect(0, edge + 3, W, H); c.clip(); c.fillStyle = "#ff7417"; c.fill(deep); c.strokeStyle = "#ff7417"; c.lineWidth = 10; c.stroke(line); c.restore();
      // (each dive's days, in one row, as the light has passed it)
      c.font = `94px ${FACE}`; let left = 44; six.forEach((d, i) => { const text = String(d.below.length), wide = c.measureText(text).width, x = Math.max(left, Math.min(1036 - wide, X((d.below[0] + (d.below.at(-1) ?? 0)) / 2) - wide / 2)), shown = part(t, lands[i], lands[i] + .3); left = x + wide + 28; if (!i) { if (go) { c.globalAlpha = Math.min(1, all + 1 - go); say(text, DAYS * (94 / DAYS) ** go, mix(38, 44, go), mix(1096, ROW, go)); } } else if (shown) { c.globalAlpha = all * shown; say(text, 94, x, mix(ROW - 150, ROW, ease(shown)), i === 5 ? "#ff8b3d" : "#fff"); } });
      c.globalAlpha = all * ease(part(t, lands[0] - .1, lands[0] + .2)); if (c.globalAlpha) say("days under water", 60, 46, ROW + 78); c.globalAlpha = all * ease(part(t, DONE + .05, DONE + .25)); if (c.globalAlpha) { const now = "by Dec 29"; say(now, 60, 1036 - c.measureText(now).width, ROW + 78, "#ff8b3d"); }
      // (from where the sea has it)
      const up = pitch(t), off = away(t), dy = height(t) - y, ahead = off * Math.cos(up) + dy * Math.sin(up), from = [W / 2 + off * .148 / ahead * SEEN, H / 2 - (dy * Math.cos(up) - off * Math.sin(up)) / ahead * SEEN], [bx, by] = [mix(from[0], X(now), all), mix(from[1], Y(tip), all)];
      const size = mix(.2375 * 1.05 * Math.sqrt(off / 6.4) / ahead * SEEN, 32, all); c.globalAlpha = 1; for (const [r, of] of /** @type {const} */ ([[size, "#fff7eb"], [size * .73, "#ff7417"]])) { c.fillStyle = of; c.beginPath(); c.arc(bx, by, r, 0, 7); c.fill(); }
    }
    const last = ease(part(t, LAST - .05, LAST + .2)); if (last) { c.globalAlpha = last; say("Sixth time", 180, 38, 960); say("since 2011", 180, 38, 1126); }
    c.globalAlpha = 1;
  };
  return { seconds: END - .65, draw };
}

/** The sea as an eye in it sees it: each point of the picture is a line of sight, bent and mirrored where it meets the waves. Its waves turn with the film.
 * It is drawn 720 points wide, and half as wide from the moment a device can't keep up. Null without WebGL, as in Lockdown Mode. */
function ocean() {
  const canvas = new OffscreenCanvas(720, 900), g = canvas.getContext("webgl2", { preserveDrawingBuffer: true });
  if (!g) return null;
  const program = /** @type {WebGLProgram} */ (g.createProgram());
  for (const [kind, text] of /** @type {[number, string][]} */ ([[g.VERTEX_SHADER, "#version 300 es\nin vec2 p; void main() { gl_Position = vec4(p, 0, 1); }"], [g.FRAGMENT_SHADER, `#version 300 es
precision highp float; uniform float calm, level, dusk, lamp, h, a, pitch, foam, since, wet, dry, cover, hour, seed; uniform vec3 zenith, horizon, tint, sun; uniform sampler2D trail; uniform float price, shown, off, fade; uniform vec2 S; out vec4 o;
float dice(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float n(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * f * (f * (f * 6. - 15.) + 10.); return mix(mix(dice(i), dice(i + vec2(1, 0)), f.x), mix(dice(i + vec2(0, 1)), dice(i + 1.), f.x), f.y); }
float cloud(vec2 p) { float v = 0., w = .5; for (int i = 0; i < 6; i++) { v += w * n(p); p = mat2(1.6, 1.2, -1.2, 1.6) * p + 7.3; w *= .5; } return v; }
// Height and slope of the waves: k of them, each shorter than the last, with sharper crests than troughs.
// (none shorter than what a point of the picture covers)
vec3 waves(vec2 p, int k, float fine) { float w = .33, f = .20, angle = .6; vec3 v = vec3(0); for (int i = 0; i < k; i++) { vec2 d = vec2(sin(angle), cos(angle)); float turns = floor(2.5 + 2.1 * sqrt(f / .2)), x = dot(p, d) * f + a * turns + float(i) * 2.4, e = exp(1.4 * (sin(x) - 1.)), seen = 1. - smoothstep(.25, .9, f * fine); if (seen <= 0.) break; v += seen * vec3(w * (e - .43), w * e * 1.4 * cos(x) * f * d); p += d * e * w * .8; angle += 2.39; f *= 1.33; w *= .715; } return v; }
vec3 sky(vec3 d) {
  float up = max(d.y, 0.), s = max(0., dot(d, sun)); vec3 c = mix(horizon, zenith, smoothstep(-.04, .75, sqrt(up) * .9)); vec2 q = d.xz / (up + .12); float v = cloud(q * .7 + hour * vec2(1.9, .6)), w = cloud(q * 1.9 + hour * vec2(2.6, .4) + 5.);
  vec3 lit = mix(mix(horizon, vec3(1), .55), tint * 1.15, s * s * .6), dim = mix(zenith, horizon, .55) * .8; c = mix(c, mix(lit, dim, smoothstep(.45, .85, w) * .6 * cover), smoothstep(.72 - .34 * cover, 1.02 - .30 * cover, v + .16 * w) * smoothstep(.0, .2, up) * .9);
  float clear = 1. - .75 * smoothstep(.7, 1., cover); return c + tint * (pow(s, 9.) * .26 + pow(s, 140.) * .8 * clear) + mix(tint, vec3(1), .6) * smoothstep(.9988, .9996, s) * 9. * clear;
}
vec3 water(float depth, vec3 d) { float up = d.y * .5 + .5; return mix(vec3(.0, .06, .12), vec3(.03, .54, .60), pow(up, 2.)) * exp(-depth * vec3(.22, .125, .10)); }
// The price: a light at LAMP, and its way there behind it, in an upright plane that leads off to the left.
const vec3 BACK = vec3(-.62, 0., .785); 
#define LAMP vec2(off * .148, off)
vec4 cord(vec3 p, vec3 d) { // (light, and how far off it is)
  vec3 at = vec3(LAMP.x, 0., LAMP.y) - p, across = vec3(BACK.z, 0., -BACK.x); float u = dot(at, across) / dot(d, across); if (u < .2) return vec4(0);
  vec3 x = p + d * u; float q = dot(x - vec3(LAMP.x, 0., LAMP.y), BACK) * 4., l = 99.; if (q < -12. || q > 505.) return vec4(0); int i0 = int(floor(q)); vec2 was; bool on = false;
  for (int i = i0 - 7; i <= i0 + 8; i++) { if (i < 0 || i > 510) { on = false; continue; } float h = texelFetch(trail, ivec2(i, 0), 0).r; vec2 v = vec2((float(i) - q) * .25, h - x.y); if (h < -900.) { on = false; continue; } if (on) { vec2 e = v - was; l = min(l, length(was + e * clamp(-dot(was, e) / dot(e, e), 0., 1.))); } was = v; on = true; }
  float wide = .06, pixel = u * .0012, old = exp(-max(q, 0.) * fade), core = smoothstep(wide + pixel, wide * .5, l) * clamp(wide / pixel * .7, .35, 1.); vec3 c = mix(vec3(1., .34, .05), vec3(1., .84, .60), smoothstep(wide, 0., l) * old) * core * 1.7 * mix(1., old, .85) + vec3(1., .32, .05) * .035 / (l * l * 2. + .05) * .42 * old * step(l, 90.);
  // (between it and the surface: how deep it was)
  if (q >= 0.) { float h = mix(texelFetch(trail, ivec2(i0, 0), 0).r, texelFetch(trail, ivec2(i0 + 1, 0), 0).r, fract(q)); if (h > -900. && h < x.y && x.y < 0.) c += vec3(1., .36, .08) * .26 * old * smoothstep(0., 7., q) * exp((h - x.y) * .35); }
  return vec4(c, u);
}
void main() {
  vec2 px = gl_FragCoord.xy, uv = (px - S * .5) / S.y * 1.7, scr = px / S.y; float roll = level * (.04 * sin(a * 2.) + .02 * sin(a * 5.)); uv = mat2(cos(roll), sin(roll), -sin(roll), cos(roll)) * uv; float shade = 1.;
  // Water that runs off the lens: a sheet at first, then drops, each a small lens of its own.
  if (wet > .02) { uv += wet * wet * .16 * vec2(cloud(scr * vec2(5., 1.1) + vec2(0., dry * 2.6)) - .5, cloud(scr * vec2(4., .9) + vec2(7., dry * 2.4)) - .5);
    for (int i = 0; i < 2; i++) { float big = 5. + 6. * float(i); vec2 m = scr * big + vec2(float(i) * 3.7 + seed * 5.3, seed * 2.7), id = floor(m); m.y += float(i) * dry * (.2 + 2. * dice(vec2(id.x, 4.))); id = floor(m); float r = dice(id + float(i) * 9.); vec2 at = fract(m) - .5 - .34 * (vec2(dice(id + 3.), dice(id + 8.)) - .5); at.y *= .82; float size = .31 * pow(r, 3.) * smoothstep(.05, .5, wet) * step(.62, r), l = length(at) / max(size, .001); if (l < 1.) { uv -= at * 2.6 * smoothstep(1., .5, l) * (1. - .3 * l); shade *= 1. - .35 * smoothstep(.7, 1., l); } } }
  float cp = cos(pitch), sp = sin(pitch); vec3 d = normalize(vec3(uv, 1.)); d.yz = mat2(cp, -sp, sp, cp) * d.yz; float yaw = .05 * sin(a); d.xz = mat2(cos(yaw), -sin(yaw), sin(yaw), cos(yaw)) * d.xz;
  vec3 eye = vec3(0., h, 0.), p = eye + d * .35, c; float g = p.y - waves(p.xz, 9, 0.).x * calm; bool under = g < 0.;
  float s = 0., last = 0.; bool hit = false; vec3 q = p;
  if (under ? d.y > .015 : d.y < 0.) {
    s = last = abs(p.y) < 1.4 ? 0. : (abs(p.y) - 1.2) / abs(d.y);
    for (int i = 0; i < 80; i++) { q = p + d * s; float v = q.y - waves(q.xz, 9, 0.).x; if (under ? v > 0. : v < 0.) { hit = true; break; } last = s; s += max(.03, abs(v) * .6) + s * .01; if (s > 700.) break; }
    if (hit) for (int i = 0; i < 7; i++) { float m = (last + s) * .5; q = p + d * m; float v = q.y - waves(q.xz, 9, 0.).x; if (under ? v > 0. : v < 0.) s = m; else last = m; } else s = abs(p.y / d.y); q = p + d * s;
  }
  if (!under) {
    if (d.y >= 0.) c = sky(d);
    else {
      vec3 v = waves(q.xz, 26, s * .0008 / max(.06, -d.y)) * vec3(1, 1.25, 1.25), nn = normalize(vec3(-v.y, 1., -v.z) * vec3(1. / (1. + s * .012), 1., 1. / (1. + s * .012))), r = reflect(d, nn); r.y = abs(r.y); float f = .02 + .98 * pow(1. - max(0., dot(-d, nn)), 5.);
      vec3 body = vec3(.008, .13, .19) + vec3(.02, .30, .29) * smoothstep(-.4, 1.1, v.x) * .7 * exp(-s * .015); c = mix(body, sky(r) * .9, f); c += vec3(1., .82, .58) * pow(max(0., dot(r, sun)), 300.) * mix(3., 1.1, smoothstep(.4, .7, sun.y));
      c = mix(c, vec3(.9, .97, .97), smoothstep(.55, 1.25, v.x + .5 * cloud(q.xz * 2.5) - .2) * .55 * exp(-s * .03)); c = mix(c, sky(normalize(vec3(d.x, .02, d.z))), smoothstep(90., 700., s) * .8);
    }
  } else {
    float depth = max(0., -p.y); vec3 fog = water(depth, d); c = fog;
    if (d.y > .015 && s < 220.) { // (the sun's own patch only from some metres down: in a short dive it would flash as the eye turns past it)
      vec3 v = waves(q.xz, 20, s * .0022 / max(.08, d.y)) * vec3(1, 1.1, 1.1), nn = normalize(vec3(v.y, -1., v.z)), r = refract(d, nn, 1.333), l;
      if (dot(r, r) > .01) { float f = .02 + .98 * pow(1. - max(0., dot(-nn, r)), 5.); l = mix(sky(r) * 1.1, water(1.5, vec3(0, -.2, 0)) * 1.6, f) + vec3(1., .93, .80) * pow(max(0., dot(r, sun)), 40.) * 2.2 * smoothstep(1., 6., depth); } else l = water(depth + 1., reflect(d, nn)) * 1.7;
      c = mix(fog, l, exp(-s * vec3(.20, .078, .064)) * exp(-depth * .012));
    }
    // Light that falls from the waves, along the sun's own way through the water.
    vec3 to = refract(-sun, vec3(0, 1, 0), .75), e1 = normalize(cross(to, vec3(1, 0, 0))), e2 = cross(to, e1); float ray = 0.;
    for (int i = 0; i < 18; i++) { float u = .5 + (float(i) + dice(px + float(i))) * .95; vec3 w = p + d * u; if (w.y > 0.) break; vec2 k = vec2(dot(w, e1), dot(w, e2)); float v = n(k * .9 + .7 * vec2(sin(a * 3.), cos(a * 2.))) * n(k * 2.1 - .8 * vec2(cos(a * 2.), sin(a * 3.))); ray += smoothstep(.30, .72, v) * exp(w.y * .17 - u * .06); }
    c += vec3(.42, .92, .88) * ray * .06;
    // What the plunge took down with it: air, in clouds that rise and thin out.
    if (foam > .01) { vec2 m = scr * 2.2 - vec2(0., since * 2.2); float v = cloud(m + 1.3 * vec2(cloud(m * 1.7 + 3.), cloud(m * 1.6 + 9.))), fine = cloud(scr * 26. - vec2(0., since * 30.)); float thick = smoothstep(1.04 - foam * .56, 1.42 - foam * .45, v + .25 * fine), beads = 0.; for (int i = 0; i < 3; i++) { vec2 b = scr * (16. + 13. * float(i)) - vec2(sin(scr.y * 9. + float(i)) * .6, since * (9. + 4. * float(i))), id = floor(b); float r = dice(id + float(i) * 5.); beads += smoothstep(.10 + .22 * r, .04 + .12 * r, length(fract(b) - .3 - .4 * vec2(dice(id + 2.), dice(id + 6.)))) * step(1. - foam * .75, r); } c = mix(c, vec3(.42, .78, .80) * exp(-depth * vec3(.16, .10, .08)) * (.55 + .5 * fine + .35 * scr.y), thick * .55); c += vec3(.50, .80, .82) * exp(-depth * vec3(.16, .10, .08)) * beads * .8 * mix(.22, 1., smoothstep(.30, .50, scr.y)) * smoothstep(.40, .75, v + .25 * foam); }
  }
  float to_ = hit ? s : under ? (d.y > .015 ? s : 80.) : (d.y < 0. ? s : 900.); vec4 k = cord(p, d); float beyond = max(0., k.w - to_); c += k.rgb * shown * (under ? exp(-min(k.w, to_) * .03) * (beyond > 0. ? .3 : 1.) : exp(-k.w * .004) * (beyond > 0. ? .55 * exp(-beyond * .12) : 1.));
  { vec3 e = vec3(LAMP.x, price, LAMP.y) - p; float u = dot(e, d), l = length(e - d * u); if (u > 0.) { float dim = u > to_ ? .5 : 1., disc = dim * step(1., lamp), big = sqrt(off / 6.4) * 1.05; c = mix(c, vec3(1., .97, .92) * 1.25, smoothstep(.25, .225, l / big) * disc); c = mix(c, vec3(1., .42, .06) * 1.05, smoothstep(.185, .165, l / big) * disc); c += vec3(1., .42, .10) * (.10 / (l * l / big / big + .10) * .55 + .5 * exp(-l / big * .9) * (under ? .5 : .15)) * dim * lamp; } }
  // The edge of the water on the lens: dark and thick below, a bright thread above.
  float skin = g / max(fwidth(g) * S.y / 1350., 1e-4); c = mix(c, vec3(.01, .12, .16), smoothstep(-34., -3., skin) * smoothstep(1., -2., skin) * .75); c = mix(c, vec3(.85, .98, .97), smoothstep(7., 2., abs(skin - 1.)) * .55);
  if (!under) c *= 1. - vec3(.62, .56, .46) * dusk; // (so that a white line reads on it, and the sun still shines)
  c *= shade * (1. - .32 * pow(length(px / S - .5) * 1.3, 3.)); float top = max(c.r, max(c.g, c.b)); c /= 1. + max(0., top - .75) * .55; o = vec4(pow(max(c, 0.), vec3(.90)) + (dice(px) - .5) / 160., 1);
}`]])) { const part = /** @type {WebGLShader} */ (g.createShader(kind)); g.shaderSource(part, text); g.compileShader(part); if (!g.getShaderParameter(part, g.COMPILE_STATUS)) throw new Error(String(g.getShaderInfoLog(part))); g.attachShader(program, part); }
  g.linkProgram(program); g.useProgram(program); g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), g.STATIC_DRAW); g.enableVertexAttribArray(0); g.vertexAttribPointer(g.getAttribLocation(program, "p"), 2, g.FLOAT, false, 0, 0);
  g.bindTexture(g.TEXTURE_2D, g.createTexture()); for (const k of [g.TEXTURE_MIN_FILTER, g.TEXTURE_MAG_FILTER]) g.texParameteri(g.TEXTURE_2D, k, g.NEAREST); for (const k of [g.TEXTURE_WRAP_S, g.TEXTURE_WRAP_T]) g.texParameteri(g.TEXTURE_2D, k, g.CLAMP_TO_EDGE);
  const wide = (/** @type {number} */ w) => { canvas.width = w; canvas.height = w * 1.25; g.viewport(0, 0, w, w * 1.25); g.uniform2f(g.getUniformLocation(program, "S"), w, w * 1.25); };
  const places = new Map(Array.from({ length: g.getProgramParameter(program, g.ACTIVE_UNIFORMS) }, (_, i) => { const { name } = /** @type {WebGLActiveInfo} */ (g.getActiveUniform(program, i)); return [name, g.getUniformLocation(program, name)]; }));
  wide(720); let before = 0, gap = 0; // (how long a picture takes, over the last ten or so: a phone that saves its battery draws 30 a second by choice)
  return (/** @type {Record<string, any>} */ now) => { if (g.isContextLost()) return null; const at = performance.now(), took = at - before; before = at; if (took < 200 && canvas.width > 360 && (gap += (took - gap) / 10) > 40) wide(360);
    for (const [name, v] of Object.entries(now)) { const at = places.get(name) ?? null; if (v instanceof Float32Array) { g.texImage2D(g.TEXTURE_2D, 0, g.R32F, v.length, 1, 0, g.RED, g.FLOAT, v); g.uniform1i(at, 0); } else typeof v === "number" ? g.uniform1f(at, v) : g.uniform3fv(at, v); } g.drawArrays(g.TRIANGLES, 0, 3); return canvas; };
}
