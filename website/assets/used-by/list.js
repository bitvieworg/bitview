// Order: Checkonchain, Sparrow Wallet, then how well a sponsor would know the name, best known first.
//
// Who uses Bitview, each linking to its own website or code, its logo (if it publishes one) in this folder: the one list the
// README's logos, the sponsors page's wall and the API page's line are
// written from, by scripts/home.mjs, which also checks this list against the folder's files.
//
// Each logo fetched once, 2026-11-18, from the org's own site, trimmed to its ink and kept as published unless noted, a PNG's
// pixels cut to 56 px tall (home.mjs).
// `dark` is for dark backgrounds (the README's dark mode), in docs/used-by/ beside it; the sponsors page's wall draws `logo`'s shape alone, in the page's ink.
//   sparrowwallet    no wordmark anywhere (its site sets the name as text): its bird from the app's own repository,
//                    github.com/sparrowwallet/sparrow, src/main/resources/image/sparrow-black-small@3x.png, and
//                    sparrow-white-small@3x.png for dark, both untrimmed (one size)
//   lookintobitcoin  https://www.lookintobitcoin.com/svg/oneline_blue-black_transparent_1246w%201.svg (the PNG inside it);
//                    no dark one published: dark is its black made white, its blue kept
//   checkonchain     https://www.checkonchain.com/ (its header's Checkonchain_Logo_2026_WHITE.svg, cdn.prod.website-files.com)
//                    is dark; no light one published: light is its white made ink
//   newhedge         https://newhedge.io/assets/newhedge_logo_fit-1e8c778f….svg (its header's; viewBox added, editor ids
//                    dropped); no dark one published: dark is it filled white
//   thebitcoinlayer  https://thebitcoinlayer.com/logos/tbl-white-edgeless.png is dark; light is a copy of it in black,
//                    as its own site's light mode shows it (there by a filter)
//   qfilabs          no wordmark anywhere (Substack sets the name as text): its mark from its og:image,
//                    substack-post-media/…/66937bef-…_1024x1024.png, its black ground made transparent; reads on both
//   papanglabs       no wordmark anywhere (its header is the mark alone): https://papanglabs.com/images/logo-encre.svg,
//                    and logo-creme.svg for dark, viewBox trimmed to the mark; light with its cream eye stripe cut out
//                    of the head instead, so the ground shows there (alike on a light ground) and the wall's shape keeps
//                    the eye
//   atreidis         its header's inline SVG at https://atreidis.app/, the four bars without its "atreidis.app" text (set
//                    in Geist, which isn't ours); reads on both
//   jameseaston      no wordmark anywhere (its header sets the name as text): its favicon, an inline SVG at
//                    https://www.jameseastonuk.com/ (fetched 2026-12-05), its "JE" text made paths in Arial Bold as the
//                    favicon names it; dark is it as published, light the tile alone with the letters cut out, so
//                    the wall's shape keeps them
//   bitcoinurpd     no wordmark anywhere (its page sets no name beside it): its favicon, https://bitcoinurpd.com/favicon.svg
//                    (fetched 2026-12-05), a white tile with a black triangle; dark is it as published, light the
//                    triangle alone (the tile is the page's own ground there)
//   daybreak        no wordmark anywhere (its header sets the name as text): its header's inline SVG at
//                    https://daybreak.aronlab.dev/ (fetched 2026-12-05), viewBox trimmed to the mark; dark is it as
//                    published, light its pale line made the ink of its own favicon (assets/favicon.svg), #0A0A0A
//   bitstatedaily   no wordmark anywhere (its header sets the name as text): its header's badge, an inline 96 px PNG
//                    at https://bitstatedaily.com/ (fetched 2026-12-05), cut to the circle its CSS shows it in; dark is
//                    it as published, light its black disk with the badge's bright details cut out, so the ground shows
//                    there and the wall's shape keeps them
//   indigodevlab    no logo anywhere: its header's avatar, https://indigodevlab.com/indigo.jpg (a photograph, also its
//                    favicon; fetched 2026-12-05), cut to the circle its header shows it in and set to 128 px; dark is
//                    it as published, light its darkness kept and its brightness cut out, so the wall's shape keeps the photo
//   axeladlerjr     https://axeladlerjr.com/assets/images/logo.svg (its header's, fetched 2026-12-05); no dark one
//                    published: dark is it filled white
//   blockunity      https://cms.blockunity.io/uploads/Blockunity_Name_only_ffefad4e53.png (its header's wordmark; its
//                    mark beside it is left out), trimmed and set to 600 px wide; is black: dark is it made white
//   criptonoticias  https://www.criptonoticias.com/wp-content/uploads/2026/01/Logo-Criptonoticias-3.png (its header's;
//                    the page itself is behind a Cloudflare challenge, so the address is from its header as another
//                    fetch read it), trimmed; its slate and blue read on both
//   paradigma       no wordmark anywhere (its header is the mark alone): https://paradigma.education/bf/a/866e4cb16caf852e7ce0cb3da4f408e0.svg
//                    (fetched 2026-12-05), viewBox trimmed to the mark; its green reads on both
//   bec             https://github.com/jptsantossilva/BEC/blob/HEAD/static/bec-logo.svg (its repository's logo, no
//                    header image on https://jptsantossilva.github.io/BEC/; fetched 2026-12-05), its "BEC" text made
//                    paths in Arial Bold as the file names it, viewBox trimmed to the ink; light as published (#172033),
//                    dark filled white
//   loopxxi          https://loopxxi.com/assets/visual/wordmark-270.webp (its header's wordmark; no SVG published; fetched
//                    2026-12-10), trimmed and kept as PNG; its cream is for dark: dark is it as published, light its
//                    cream made the site's own ink (#121211)
//   frameterminal   https://frameterminal.com/frame-terminal-logo.png (its header's wordmark; fetched 2026-12-10, as all
//                    below): its white is for dark; light is it made ink
//   bitcoinpages    https://bitcoinpages.org/assets/images/logo02.png (its header's wordmark, its "Bitcoin Only" stamp
//                    left out); dark is its grey made pale
//   bitcoinaddict   https://www.bitcoinaddict.com/images/bad-logo-image.png and bad-logo-image-white.png for dark (the
//                    Internet Archive's copies: the site answers a fetch with a challenge); light has the disc's white B
//                    cut out, so the wall's shape keeps it
//   tradenorte      https://tradenorte.com/wp-content/uploads/2026/11/tradenorte-logo.png; dark is its navy made pale
//   bitcoinhoje     https://bitcoinprahoje.com.br/branding/bitcoin-hoje-desktop-v20.svg, its B and name (the tagline and
//                    "AIE CORE" left out); its near-white is for dark: light is that made ink
//   veltarq         https://veltarq.com/brand/veltarq-wordmark.webp; its silver is for dark: light is it made ink, its
//                    blue kept
//   glimpse         https://glimpse.markets/landing/img/logo.svg (its app's own); white is for dark: light is it made ink
//   entekhab        https://entekhab.net/assets/logo-h.webp (its name in Persian, so the name is set beside it); its
//                    gold and black read on both
//   dcacafe         https://dcacafe.com/IMG_9110.png (its header's), its white ground made transparent; dark is its
//                    black made pale
//   isbtccheap      https://isbtccheap.com/logo-isbtccheap.png (a round badge): dark is it as published, light its dark
//                    disc cut out and its white made ink, so the wall's shape keeps the dial
//   4dan            https://4dan.app/logo-mark.png, its navy tile cut out; its gold and blue read on both
//   bitcoinyears    https://bitcoinyears.com/icon-96.png, the hourglass cut out of its orange tile (alike on dark, and
//                    the wall's shape keeps it)
//   bulldata        https://bulldata.app/icon.svg, "BD" cut out of its tile in the same way
//   tradethecycle   its header's inline SVG at https://tradethecycle.com/; its white is for dark: light is it made the
//                    ink of its icon.svg
//   onekrypto       no wordmark file (its header sets the name as text): its header's inline SVG mark at
//                    https://www.onekrypto.de/, its stem in the two colours of its icon.svg
//   meridian        its header's inline SVG mark at https://getmeridian.xyz/, in its icon's two colours: its dark on
//                    light, its green on dark
//   criptodata      its sidebar's inline SVG mark at https://criptodata.com/mercado/rede-bitcoin.php, in its tile's dark
//                    green on light and mint on dark
//   algotrade       its header's mark, https://algotrade.io/assets/logo-small.svg (fetched 2026-12-28); its colours read
//                    on both
//   prudens          no wordmark file (its header sets the name as text): https://prudens.money/favicon.svg (fetched
//                    2026-12-29), a glowing light on a dark tile; dark is it as published, light the light alone, its
//                    disc and rim drawn flat without tile or glow, so the wall's one colour keeps it
//   onchainmind     its header's mark, https://onchainmind.io/_ocm/mark.png (fetched 2026-12-29, as all below), set to
//                    56 px tall, its thin lines made three times as opaque so they hold at this size; reads on both
//   trendonset      its header's mark, https://trendonset.net/favicon.svg, black bars on a yellow tile: dark is it as
//                    published, light the bars alone, all in their black, so the wall's one colour keeps them
//   trdesk          its header's inline SVG mark at https://trdesk.com/on-chain, without its name set as text; its
//                    green reads on both
//   perly           https://charts.perly.io/brand/perly-mark.svg, a pale pearl: dark is it as published, light its
//                    disc flat in its rim's colour with the glint cut out, so the wall's one colour keeps it
//   estrategiabitcoin  https://estrategiabitcoin.com.br/assets/marca/logo.png (its header's), set to 56 px tall: dark is
//                    it as published, light its yellow and its white ₿ cut out, so the wall's shape keeps the flag
//   btcanalysis     https://btc-analysis.com/images/logo.png (its dashboard's watermark; its header shows the 64 px copy;
//                    fetched 2026-12-31), a drawing on a navy tile, no text in it: the tile and the faint candles behind
//                    cut out, set to 56 px tall, its metadata left behind; dark is it as published, light its white
//                    parts made the tile's navy
//   marketslive     no wordmark file (its header sets the name as text): https://marketslive.eu/favicon.svg (fetched
//                    2026-12-31, as the next), its line and dot without the dark tile; their green and red read on both
//   bitcointerminal  its header's mark, https://bitcoin-terminal.com/assets/assets/brand/mark.36f91aa366b0bae3f50e97e2101375c6.png,
//                    set to 56 px tall: dark is it as published, light its white ₿ cut out, so the wall's shape keeps it
//
// No logo here: none fetched, or none that reads at this size. The wall sets those names in a line of their own, under the
// logos.

/**
 * @typedef {object} User
 * @property {string} name
 * @property {string} url its website, or its code when it has none that answers
 * @property {string} [logo] the file's name in this folder, for light backgrounds (and its shape for the sponsors page's wall); without
 *   one, the name alone is shown
 * @property {string} [dark] the file's name for dark backgrounds, when `logo` doesn't read on them
 * @property {true} [mark] the logo is a mark alone: the name is set beside it, in the page's own font
 * @property {number} [scale] the logo's height against the others' (1), so all read at one optical height
 */

/** The words over the list, saying we know only some of its users. */
export const USED_BY = "Used by many projects, including";

/** In the order shown. @type {User[]} */
export const USERS = [
  { name: "Checkonchain", url: "https://www.checkonchain.com/", logo: "checkonchain.svg", dark: "checkonchain-dark.svg", scale: 1.15 },
  { name: "Sparrow Wallet", url: "https://sparrowwallet.com/", logo: "sparrowwallet.png", dark: "sparrowwallet-dark.png", mark: true, scale: 1.1 },
  { name: "Look Into Bitcoin", url: "https://www.lookintobitcoin.com/", logo: "lookintobitcoin.png", dark: "lookintobitcoin-dark.png", scale: 0.85 },
  { name: "The Bitcoin Layer", url: "https://thebitcoinlayer.com/", logo: "thebitcoinlayer.png", dark: "thebitcoinlayer-dark.png", scale: 1.3 },
  { name: "CriptoNoticias", url: "https://www.criptonoticias.com/", logo: "criptonoticias.png" },
  { name: "Newhedge", url: "https://newhedge.io/", logo: "newhedge.svg", dark: "newhedge-dark.svg", scale: 0.85 },
  { name: "Axel Adler Jr", url: "https://axeladlerjr.com/", logo: "axeladlerjr.svg", dark: "axeladlerjr-dark.svg", scale: 0.9 },
  { name: "On-Chain Mind", url: "https://onchainmind.io/", logo: "onchainmind.png", mark: true, scale: 1.2 },
  { name: "Timechain Index", url: "https://bitview.timechainindex.com/" },
  { name: "Secret Satoshis", url: "https://secretsatoshis.com/" },
  { name: "BTC-Analysis.com", url: "https://btc-analysis.com/", logo: "btcanalysis.png", dark: "btcanalysis-dark.png", mark: true, scale: 1.3 },
  { name: "Bitcoin Addict Thailand", url: "https://www.bitcoinaddict.com/", logo: "bitcoinaddict.png", dark: "bitcoinaddict-dark.png", scale: 1.35 },
  { name: "Blockunity", url: "https://blockunity.io/", logo: "blockunity.png", dark: "blockunity-dark.png", scale: 0.6 },
  { name: "QFI Labs", url: "https://qfilabs.substack.com/", logo: "qfilabs.png", mark: true },
  { name: "Glimpse", url: "https://glimpse.markets/", logo: "glimpse.svg", dark: "glimpse-dark.svg", scale: 1.15 },
  { name: "Loop XXI", url: "https://loopxxi.com/", logo: "loopxxi.png", dark: "loopxxi-dark.png", scale: 1.3 },
  { name: "Papang Labs", url: "https://papanglabs.com/", logo: "papanglabs.svg", dark: "papanglabs-dark.svg", mark: true, scale: 0.85 },
  { name: "Paradigma Education", url: "https://paradigma.education/", logo: "paradigma.svg", mark: true, scale: 1.2 },
  { name: "Bitcoin Pages", url: "https://bitcoinpages.org/", logo: "bitcoinpages.png", dark: "bitcoinpages-dark.png", scale: 0.85 },
  { name: "The Sanctis Letter", url: "https://thesanctisletter.valuex-invest.com/" },
  { name: "James Easton", url: "https://www.jameseastonuk.com/", logo: "jameseaston.svg", dark: "jameseaston-dark.svg", mark: true },
  { name: "Trade The Cycle", url: "https://tradethecycle.com/", logo: "tradethecycle.svg", dark: "tradethecycle-dark.svg", scale: 1.3 },
  { name: "OneKrypto", url: "https://www.onekrypto.de/", logo: "onekrypto.svg", dark: "onekrypto-dark.svg", mark: true, scale: 1.1 },
  { name: "Criptodata", url: "https://criptodata.com/", logo: "criptodata.svg", dark: "criptodata-dark.svg", mark: true, scale: 0.85 },
  { name: "TradeNorte", url: "https://tradenorte.com/", logo: "tradenorte.png", dark: "tradenorte-dark.png", scale: 1.1 },
  { name: "Bitcoin URPD", url: "https://bitcoinurpd.com/", logo: "bitcoinurpd.svg", dark: "bitcoinurpd-dark.svg", mark: true },
  { name: "Bitcoin Years", url: "https://bitcoinyears.com/", logo: "bitcoinyears.png", mark: true },
  { name: "LiquidityMapperFast", url: "https://liquiditymapper.com/" },
  { name: "Frame Terminal", url: "https://frameterminal.com/", logo: "frameterminal.png", dark: "frameterminal-dark.png", scale: 0.85 },
  { name: "Daybreak", url: "https://daybreak.aronlab.dev/", logo: "daybreak.svg", dark: "daybreak-dark.svg", mark: true, scale: 0.7 },
  { name: "DCAcafé", url: "https://dcacafe.com/", logo: "dcacafe.png", dark: "dcacafe-dark.png", scale: 1.15 },
  { name: "Is BTC Cheap?", url: "https://isbtccheap.com/", logo: "isbtccheap.png", dark: "isbtccheap-dark.png", mark: true, scale: 1.3 },
  { name: "Algotrade.io", url: "https://algotrade.io/", logo: "algotrade.svg", mark: true },
  { name: "Atreidis", url: "https://atreidis.app/", logo: "atreidis.svg", mark: true },
  { name: "BitStateDaily", url: "https://bitstatedaily.com/", logo: "bitstatedaily.png", dark: "bitstatedaily-dark.png", mark: true, scale: 1.1 },
  { name: "Indigo Dev Lab", url: "https://indigodevlab.com/", logo: "indigodevlab.png", dark: "indigodevlab-dark.png", mark: true, scale: 1.1 },
  { name: "BEC", url: "https://jptsantossilva.github.io/BEC/", logo: "bec.svg", dark: "bec-dark.svg", scale: 0.6 },
  { name: "Entekhab", url: "https://entekhab.net/", logo: "entekhab.png", mark: true, scale: 1.4 },
  { name: "Bitcoin Hoje", url: "https://bitcoinprahoje.com.br/", logo: "bitcoinhoje.svg", dark: "bitcoinhoje-dark.svg", scale: 1.1 },
  { name: "BTCEveryDay", url: "https://btceveryday.ai/" },
  { name: "FYNX", url: "https://fynxnews.com/" },
  { name: "BullData", url: "https://bulldata.app/", logo: "bulldata.svg", mark: true },
  { name: "Meridian", url: "https://getmeridian.xyz/", logo: "meridian.svg", dark: "meridian-dark.svg", mark: true },
  { name: "VELTARQ", url: "https://veltarq.com/", logo: "veltarq.png", dark: "veltarq-dark.png", scale: 0.65 },
  { name: "W-Spot", url: "https://w-spot.app/" },
  { name: "4dan", url: "https://4dan.app/", logo: "4dan.png", mark: true, scale: 1.3 },
  { name: "All Of These Words", url: "https://charts.allofthesewords.com/" },
  { name: "The Economic Node", url: "https://theeconomicnode.com/" },
  { name: "prudens.money", url: "https://prudens.money/", logo: "prudens.svg", dark: "prudens-dark.svg", mark: true },
  { name: "TRdesk", url: "https://trdesk.com/", logo: "trdesk.svg", mark: true },
  { name: "Perly Charts", url: "https://charts.perly.io/", logo: "perly.svg", dark: "perly-dark.svg", mark: true },
  { name: "trendonset", url: "https://trendonset.net/en/", logo: "trendonset.svg", dark: "trendonset-dark.svg", mark: true },
  { name: "Estratégia Bitcoin", url: "https://estrategiabitcoin.com.br/", logo: "estrategiabitcoin.png", dark: "estrategiabitcoin-dark.png", mark: true },
  { name: "marketslive.eu", url: "https://marketslive.eu/en/bitcoin-alert/", logo: "marketslive.svg", mark: true, scale: 0.9 },
  { name: "Bitcoin Terminal", url: "https://bitcoin-terminal.com/", logo: "bitcointerminal.png", dark: "bitcointerminal-dark.png", mark: true, scale: 1.1 },
  { name: "The HODL Report", url: "https://pathtobitcoin.xyz/the-hodl-report/" },
  { name: "The Daily Ledger", url: "https://unclejim7.github.io/The-Daily-Ledger/" },
  { name: "market-lab", url: "https://nilsonjacobcosta.github.io/market-lab/monitor/terminal-bitcoin/" },
  { name: "Radar Bitcoin", url: "https://t.me/radar_bitcoin_br" },
  { name: "Ura Bot", url: "https://github.com/victorabarros/ura-bot" },
  { name: "analyst-weinstein", url: "https://github.com/dzianisv/NonFinancialAdviceAgents/tree/HEAD/.agents/skills/analyst-weinstein" },
  { name: "zcrypto-kraken", url: "https://github.com/zhaow-de/zcrypto-kraken" },
  { name: "SHRINCS+ research", url: "https://github.com/FF-GardenFn/shrincs-plus-research" },
  { name: "Four-day migration, rechecked", url: "https://gist.github.com/anlan666/711de4b0dc6e3a93bcb83ff3dc5cd5c3" },
  { name: "Hashcover P-521 test", url: "https://gist.github.com/pythonyx135793/86eb2778e80300fd06552a9d4a4a5684" },
  { name: "Maftia Quant", url: "https://github.com/lutfi-zain/quant.maftia.tech" },
  { name: "AdaptiveSats", url: "https://shrutisasi.github.io/AdaptiveSats/" },
  { name: "BTC Pro", url: "https://btc-pro-mocha.vercel.app/" },
  { name: "BTC Quant Analytics", url: "https://btc.thunderkill016.workers.dev/market" },
  { name: "BTC Fundamental Desk", url: "https://binance-dashboard-nu.vercel.app/" },
  { name: "Tardis", url: "https://biggerontheinside.dev/" },
  { name: "ISP Signal Generator", url: "https://github.com/lutfi-zain/isp-signal-generator" },
  { name: "Multi-Chain On-Chain Regime", url: "https://github.com/IndigoNakamoto/multi-chain-onchain-regime" },
  { name: "Open Regime", url: "https://github.com/RThong/open-regime" },
  { name: "kanpan", url: "https://github.com/hxhyyy/kanpan-desktop" },
  { name: "MVRV Z-Score Dashboard", url: "https://github.com/timinguniq/mvrv" },
  { name: "KryptoSteuerTool", url: "https://github.com/MaximilianMueller2/KryptoSteuerTool" },
  { name: "bitcoin-workbench", url: "https://github.com/VincenzoImp/bitcoin-workbench" },
  { name: "tradespace", url: "https://github.com/kygura/tradespace" },
  { name: "The Orange Line", url: "https://github.com/TheOrangeLineBTC/TheOrangeLine" },
  { name: "BTC Quantum Radar", url: "https://btcquantumradar.com/" },
  { name: "Bitcoin Migration Simulator", url: "https://bitcoinmigration.org/" },
  { name: "AFPBTC", url: "https://afpbtc.com/" },
  { name: "Bitcoin Panorama", url: "https://db.btchao.com/" },
  { name: "보리차트", url: "https://coin-desk.pages.dev/" },
  { name: "Signal Record", url: "https://obi1kn.github.io/signal-record/" },
  { name: "Tidemark", url: "https://north7.github.io/tidemark/" },
  { name: "BTC cycle dashboard", url: "https://visako95.github.io/btc-cycle-dashboard/" },
  { name: "Onchain Edge Index", url: "https://marnenibitmex1-maker.github.io/onchain-edge-index/" },
  { name: "macro-hub", url: "https://lde1988.github.io/macro-hub/" },
  { name: "Atlas", url: "https://hanklu2020.github.io/Atlas/" },
  { name: "Quantumclock", url: "https://alfred-pennyworth-ai.github.io/quantumclock/" },
  { name: "El barco que ancla el pasado", url: "https://coconudoxxx.github.io/bship-bitcoin/" },
  { name: "The Vigilance", url: "https://campion21.github.io/the-vigilance/" },
  { name: "my-chart", url: "https://jaake01.github.io/my-chart/" },
  { name: "Bitcoin Explorer", url: "https://razivex.github.io/bitcoin-explorer/" },
  { name: "JustHodl AI", url: "https://github.com/ElMooro/si" },
  { name: "hyperV", url: "https://github.com/idrode/HyperV" },
  { name: "MyCharts", url: "https://github.com/Krypton25/MyCharts" },
  { name: "Монитор Bitcoin", url: "https://github.com/ML371KL/temp-zero-inode-838" },
  { name: "MacroEconomy DataAnalyzer", url: "https://github.com/Nikir2333/MacroEconomy_DataAnalyzer" },
  { name: "Quant BTC Cycle Valuation", url: "https://github.com/AlfiMaulanaA/Quan-BTC-Val" },
  { name: "cryptowatch", url: "https://github.com/kydlikebtc/cryptowatch" },
  { name: "Delta URPD Agent", url: "https://github.com/rogertan1977/btc-urpd-tactical-lens" },
  { name: "Bitcoin Indicator Dashboard", url: "https://github.com/soukxaysana77/indicator_btc" },
  { name: "ClarionChain", url: "https://github.com/tjw74/dc_clarionchain" },
  { name: "Corvus", url: "https://github.com/xguot/corvus" },
  { name: "udash", url: "https://github.com/xjmzx/udash" },
  { name: "Bitview skill", url: "https://github.com/aioli3/bitview-skill" },
];
