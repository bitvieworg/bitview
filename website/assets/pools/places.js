// @ts-check
// Where each pool says it is, and where it began: the one table of both, each with what says so, for every page that
// names a pool's place (Globe, Miners). A pool's office is the headquarters or head office its company names: an address
// alone (an incorporation, a registered office, an office in some town) is told in `says` and gives no place, and a pool
// that has stopped has none now. A pool or a question missing here has nothing listed, which doesn't say anyone looked.

/** By ISO 3166-1's codes. */
export const COUNTRIES = {
  US: "United States", CN: "China", SG: "Singapore", CZ: "Czechia", HK: "Hong Kong", SE: "Sweden", AU: "Australia", JP: "Japan", IN: "India",
};

/** @typedef {{ country: keyof typeof COUNTRIES, city: string, at: [longitude: number, latitude: number] }} Place  city: the country's name again where no town is known, `at` then its middle */
/** @satisfies {Record<string, Place>} */
export const PLACES = {
  rochester: { country: "US", city: "Rochester, New York", at: [-77.6, 43.2] },
  hallandale: { country: "US", city: "Hallandale Beach, Florida", at: [-80.1, 26] },
  vegas: { country: "US", city: "Las Vegas", at: [-115.1, 36.2] },
  austin: { country: "US", city: "Austin, Texas", at: [-97.7, 30.3] },
  seattle: { country: "US", city: "Seattle", at: [-122.3, 47.6] },
  cheyenne: { country: "US", city: "Cheyenne, Wyoming", at: [-104.8, 41.1] },
  singapore: { country: "SG", city: "Singapore", at: [103.8, 1.35] },
  hongkong: { country: "HK", city: "Hong Kong", at: [114.2, 22.3] },
  prague: { country: "CZ", city: "Prague", at: [14.4, 50.1] },
  beijing: { country: "CN", city: "Beijing", at: [116.4, 39.9] },
  shanghai: { country: "CN", city: "Shanghai", at: [121.5, 31.2] },
  shenzhen: { country: "CN", city: "Shenzhen", at: [114.1, 22.5] },
  chengdu: { country: "CN", city: "Chengdu", at: [104.1, 30.7] },
  wenzhou: { country: "CN", city: "Wenzhou", at: [120.7, 28] },
  china: { country: "CN", city: "China", at: [112, 33] },
  stockholm: { country: "SE", city: "Stockholm", at: [18.1, 59.3] },
  sweden: { country: "SE", city: "Sweden", at: [15, 62] },
  australia: { country: "AU", city: "Australia", at: [134, -25] },
  tokyo: { country: "JP", city: "Tokyo", at: [139.7, 35.7] },
  japan: { country: "JP", city: "Japan", at: [138.3, 36.2] },
  india: { country: "IN", city: "India", at: [79, 22] },
};

/** @typedef {{ place?: keyof typeof PLACES, says: string, source: string, date: string }} Told  says: a sentence whose subject is the pool; date: when its source was read */
/** By the server's slug. @type {Record<string, { office?: Told, began?: Told }>} */
export const POOLS = {
  foundryusa: {
    office: { place: "rochester", says: "Says it is headquartered in Rochester, New York.", source: "https://www.marketminute.com/article/bizwire-2026-11-30-foundry-usa-pool-introduces-pplns-payouts-backed-by-the-worlds-largest-bitcoin-mining-pool", date: "2026-12-22" },
    began: { place: "rochester", says: "Its company was based in Rochester, New York, when it was announced in 2020.", source: "https://www.sttinfo.fi/tiedote/69887293/-dcg-enters-into-bitcoin-mining-with-newest-subsidiary-foundry?publisherId=58763726", date: "2026-12-22" },
  },
  antpool: {
    office: { place: "singapore", says: "Said in October 2021 that Singapore was becoming its headquarters.", source: "https://forkast.news/crypto-mining-pool-antpool-ip-access-mainland-china/", date: "2026-12-22" },
    began: { place: "beijing", says: "Opened in 2014 by Bitmain, a company of Beijing.", source: "https://fortune.com/2018/06/08/bitcoin-mining-billionaire-bitmain-jihan-wu", date: "2026-12-23" },
  },
  spiderpool: {
    office: { place: "singapore", says: "Its company says it is headquartered in Singapore.", source: "https://www.crypto-reporter.com/newsfeed/spider-digital-technology-ltd-and-starlink-ai-acquisition-corporation-announce-definitive-business-combination-agreement-132941/", date: "2026-12-22" },
  },
  f2pool: {
    began: { place: "wenzhou", says: "Says it began in Wenzhou, China.", source: "https://f2pool.io/mining/insights/20201209-founding-chinas-first-mining-pool/", date: "2026-12-22" },
  },
  viabtc: {
    began: { place: "shenzhen", says: "Founded in May 2016; CB Insights, a directory of companies, puts it in Shenzhen.", source: "https://www.cbinsights.com/company/viabtc", date: "2026-12-23" },
  },
  marapool: {
    office: { place: "hallandale", says: "Gives its head office in Hallandale Beach, Florida.", source: "https://ir.mara.com/sec-filings/all-sec-filings/content/0001507605-26-000007/0001507605-26-000007.pdf", date: "2026-12-22" },
    began: { place: "vegas", says: "Its company gave its head office in Las Vegas when the pool began, in 2021.", source: "https://ir.mara.com/sec-filings/all-sec-filings/content/0001493152-21-006139/form10-k.htm", date: "2026-12-22" },
  },
  luxor: {
    office: { says: "Lists an office in Bellevue, Washington, without calling it the head office.", source: "https://luxor.tech/about", date: "2026-12-22" },
    began: { place: "seattle", says: "Founded in 2017; reported in 2021 as a company of Seattle.", source: "https://cointelegraph.com/news/bitcoin-miner-luxor-eyes-north-american-expansion-with-5m-funding-round", date: "2026-12-23" },
  },
  ocean: {
    office: { says: "Its terms list an office in Cheyenne, Wyoming, without calling it the head office.", source: "https://ocean.xyz/docs/terms", date: "2026-12-22" },
    began: { place: "cheyenne", says: "Opened in 2023 by Mummolin, which announced it from Cheyenne as a Wyoming company.", source: "https://www.prnewswire.com/news-releases/jack-dorsey-leads-seed-round-in-support-of-oceans-mission-to-decentralize-bitcoin-mining-globally---announces-launch-at-future-of-bitcoin-mining-conference-301999073.html", date: "2026-12-23" },
  },
  braiinspool: {
    office: { place: "prague", says: "Says its headquarters are in Prague.", source: "https://braiins.com/jobs", date: "2026-12-22" },
    began: { place: "prague", says: "Says it began in Prague.", source: "https://braiins.com/blog/braiins-acquires-remaining-stake-in-braiins-pool-slush-focusing-on-satoshilabs", date: "2026-12-22" },
  },
  braiinssolo: {
    office: { place: "prague", says: "Its company says its headquarters are in Prague.", source: "https://braiins.com/jobs", date: "2026-12-22" },
  },
  emcdpool: {
    office: { place: "hongkong", says: "Reported in 2023 as naming Hong Kong its headquarters.", source: "https://hashrateindex.com/blog/what-is-the-emcd-bitcoin-mining-pool/", date: "2026-12-22" },
  },
  poolin: {
    office: { says: "Reported in 2026 as based in Singapore; no statement of its own found.", source: "https://decrypt.co/374289/poolin-bitcoin-biggest-mining-pools-files-bankruptcy", date: "2026-12-22" },
    began: { place: "beijing", says: "Founded in Beijing in 2017 by Kevin Pan, Fa Zhu and Tianzhao Li.", source: "https://decrypt.co/374289/poolin-bitcoin-biggest-mining-pools-files-bankruptcy", date: "2026-12-22" },
  },
  cloverpool: {
    began: { place: "beijing", says: "Opened in 2016, as BTC.com, by Bitmain, a company of Beijing.", source: "https://fortune.com/2018/06/08/bitcoin-mining-billionaire-bitmain-jihan-wu", date: "2026-12-23" },
  },
  sbicrypto: {
    began: { place: "tokyo", says: "Opened to the public in 2021 by SBI Crypto, a company of Tokyo.", source: "https://sbicrypto.com/legal", date: "2026-12-23" },
  },
  // Stopped: an office they had gives no place.
  ghashio: {
    office: { says: "Its company, CEX.IO, was reported in 2014 as headquartered in London.", source: "https://cointelegraph.com/news/jeffrey-smith-of-cex-io-on-business-perspectives-and-development", date: "2026-12-22" },
  },
  btcc: {
    began: { place: "shanghai", says: "Opened in 2014 by BTC China, based in Shanghai.", source: "http://web.archive.org/web/2015id_/http://www.coindesk.com/btc-china-adds-mining-pool-merchant-payment-services/", date: "2026-12-22" },
  },
  bwpool: {
    began: { place: "shenzhen", says: "Run by BW, whose parent group, Bitbank, gave its headquarters in Shenzhen.", source: "https://bitcoinmagazine.com/press-releases/bitbank-weighs-ethereum", date: "2026-12-23" },
  },
  bixin: {
    began: { place: "beijing", says: "Opened in 2016 by HaoBTC, reported as based in Beijing.", source: "https://news.bitcoin.com/chinese-wallet-exchange-service-haobtc-opens-platform-bitcoin-pool-mining/", date: "2026-12-22" },
  },
  asicminer: {
    began: { place: "china", says: "A forum post of 2012 puts the people behind it in China.", source: "https://bitcointalk.org/index.php?topic=99497.0", date: "2026-12-22" },
  },
  "1thash": {
    began: { place: "chengdu", says: "Opened in 2019 by Valarhash, after it built a mine in Chengdu, China.", source: "https://decrypt.co/24844/chinese-bitcoin-mining-operator-shutters-major-pool-profitability-tanks", date: "2026-12-22" },
  },
  bytepool: {
    began: { place: "chengdu", says: "Opened in 2019 by Valarhash, after it built a mine in Chengdu, China.", source: "https://decrypt.co/24844/chinese-bitcoin-mining-operator-shutters-major-pool-profitability-tanks", date: "2026-12-22" },
  },
  lubiancom: {
    began: { place: "china", says: "Reported in 2020, its first year, as a new pool based in China.", source: "https://www.newsbtc.com/news/bitcoin-arms-race-kicks-off-as-new-chinese-mining-pool-makes-a-splash/", date: "2026-12-22" },
  },
  cointerra: {
    began: { place: "austin", says: "Its company says it was founded in Austin, Texas, in 2013.", source: "https://prnewswire.com/news-releases/cointerra-announces-bitcoin-mining-contracts-powered-by-truepeta-technology---from-200-ghs-to-1-phs-258920211.html", date: "2026-12-22" },
  },
  kncminer: {
    began: { place: "stockholm", says: "Founded in Stockholm, Sweden, in 2013.", source: "https://www.mynewsdesk.com/se/gpbullhound/pressreleases/gp-bullhound-advises-bitcoin-global-technology-leader-kncminer-on-15m-series-b-investment-round-1113058", date: "2026-12-22" },
  },
  ozcoin: {
    began: { place: "australia", says: "Announced in 2011 as a new Australian pool.", source: "https://bitcointalk.org/index.php?topic=14085.0", date: "2026-12-22" },
  },
  gbminers: {
    began: { place: "india", says: "Reported in 2016 as the first pool based in India.", source: "https://cointelegraph.com/news/indias-path-to-bitcoin-adoption-interview-with-the-largest-non-chinese-mining-pool", date: "2026-12-22" },
  },
};

/** Where a pool began, or has its head office; nothing where no town or country is listed. */
export const placeOf = (/** @type {string} */ slug, /** @type {"began" | "office"} */ which) => {
  const place = POOLS[slug]?.[which]?.place;
  return place && PLACES[place];
};
/** The same place's country, spelled out. @returns {string | undefined} */
export const countryOf = (/** @type {string} */ slug, /** @type {"began" | "office"} */ which) => {
  const place = placeOf(slug, which);
  return place && COUNTRIES[place.country];
};
