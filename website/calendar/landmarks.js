// @ts-check
// Named days, picked by hand. CHAIN entries name a block, so their date is read from the chain; OUTSIDE entries happened
// away from the chain, name their date and link to their source. Checked source by source on 29 November 2026
// (calendar-events-20261129), the words made plainer here.

/** @type {{ height: number, text: string }[]} */
export const CHAIN = [
  { height: 0, text: "The first block. It quotes that day’s front page of The Times." },
  { height: 1, text: "The second block, six days after the first." },
  { height: 170, text: "Satoshi Nakamoto sends 10 bitcoin to Hal Finney, the first payment from one person to another." },
  { height: 57_043, text: "Laszlo Hanyecz pays 10,000 bitcoin for two pizzas." },
  { height: 74_638, text: "A bug creates 184 billion bitcoin. Within hours a fix is out and the chain goes on without it." },
  { height: 225_430, text: "Two versions of the software split the chain. Miners agree on one side within hours." },
  { height: 478_558, text: "The last block shared with Bitcoin Cash, which splits off at the next one." },
  { height: 481_824, text: "SegWit takes effect: signatures move to their own part of the block, and more payments fit." },
  { height: 709_632, text: "Taproot takes effect, a new kind of address and signature." },
  { height: 767_430, text: "The first ordinals inscription: a picture written into a transaction." },
];

/** @type {{ date: string, text: string, link: string }[]} */
export const OUTSIDE = [
  {
    date: "2009-01-08",
    text: "Satoshi Nakamoto announces the first version of the software on a mailing list.",
    link: "https://www.metzdowd.com/pipermail/cryptography/2009-January/014994.html",
  },
  { date: "2010-07-18", text: "The Mt. Gox exchange opens.", link: "https://bitcointalk.org/index.php?topic=444.0" },
  {
    date: "2010-12-12",
    text: "Satoshi Nakamoto posts on the Bitcoin forum for the last time.",
    link: "https://bitcointalk.org/index.php?topic=2228.msg29479#msg29479",
  },
  {
    date: "2011-06-19",
    text: "A stolen account sells bitcoin on Mt. Gox, and the exchange stops trading for a week.",
    link: "https://web.archive.org/web/20110919162635/https://mtgox.com/press_release_20110630.html",
  },
  {
    date: "2013-10-01",
    text: "US agents arrest Ross Ulbricht and seize the Silk Road market.",
    link: "https://www.justice.gov/usao-sdny/pr/manhattan-us-attorney-announces-seizure-additional-28-million-worth-bitcoins-belonging",
  },
  {
    date: "2013-12-05",
    text: "China’s central bank bars banks from handling bitcoin.",
    link: "https://www.theregister.com/on-prem/2013/12/05/peoples-bank-of-china-bans-bitcoin-over-drugs-and-guns-trade-fears/528411",
  },
  {
    date: "2014-02-07",
    text: "Mt. Gox stops all bitcoin withdrawals.",
    link: "https://web.archive.org/web/20150225050403/http://www.coindesk.com/mt-gox-halts-bitcoin-withdrawals-price-drop/",
  },
  {
    date: "2014-02-28",
    text: "Mt. Gox files for bankruptcy protection and reports about 850,000 bitcoin missing.",
    link: "https://www.mtgox.com/img/pdf/20140228-announcement_eng.pdf",
  },
  { date: "2015-09-17", text: "A US regulator, the CFTC, finds that bitcoin is a commodity.", link: "https://www.cftc.gov/PressRoom/PressReleases/7231-15" },
  {
    date: "2015-10-22",
    text: "The EU’s top court rules that exchanging money for bitcoin carries no value added tax.",
    link: "https://curia.europa.eu/jcms/upload/docs/application/pdf/2015-10/cp150128en.pdf",
  },
  {
    date: "2016-08-02",
    text: "About 120,000 bitcoin are stolen from users of the Bitfinex exchange.",
    link: "https://web.archive.org/web/20160804182728/http://www.reuters.com/article/us-bitfinex-hacked-hongkong-idUSKCN10E0KP",
  },
  { date: "2017-04-01", text: "A Japanese law takes effect that makes bitcoin exchanges register.", link: "https://www.fsa.go.jp/en/news/2017/20170930-1/02.pdf" },
  {
    date: "2017-11-08",
    text: "The organizers of SegWit2x call off their plan for bigger blocks.",
    link: "https://web.archive.org/web/20180101035750/https://lists.linuxfoundation.org/pipermail/bitcoin-segwit2x/2017-November/000685.html",
  },
  {
    date: "2017-12-10",
    text: "Cboe begins trading bitcoin futures, a first for a major US exchange.",
    link: "https://fortune.com/2017/12/11/bitcoin-futures-price-launch-cboe/",
  },
  { date: "2018-09-20", text: "Bitcoin Core discloses a bug that could have created extra coins, fixed two days earlier.", link: "https://bitcoincore.org/en/2018/09/20/notice/" },
  {
    date: "2020-08-11",
    text: "MicroStrategy announces it has bought 21,454 bitcoin.",
    link: "https://www.sec.gov/Archives/edgar/data/1050446/000119312520215604/d921849dex991.htm",
  },
  {
    date: "2020-10-21",
    text: "PayPal announces that its customers will be able to buy bitcoin.",
    link: "https://web.archive.org/web/20201023044615/https://newsroom.paypal-corp.com/2020-10-21-PayPal-Launches-New-Service-Enabling-Users-to-Buy-Hold-and-Sell-Cryptocurrency",
  },
  {
    date: "2021-02-08",
    text: "Tesla discloses that it has bought $1.5 billion of bitcoin.",
    link: "https://www.sec.gov/Archives/edgar/data/1318605/000156459021004599/tsla-10k_20201231.htm",
  },
  {
    date: "2021-05-21",
    text: "China’s government calls for a crackdown on bitcoin mining.",
    link: "https://www.gov.cn/xinwen/2021-05/21/content_5610192.htm",
  },
  {
    date: "2021-09-07",
    text: "Bitcoin becomes legal tender in El Salvador.",
    link: "https://www.npr.org/2021/09/07/1034838909/bitcoin-el-salvador-legal-tender-official-currency-cryptocurrency",
  },
  {
    date: "2021-09-24",
    text: "China’s central bank and nine other bodies declare bitcoin businesses illegal.",
    link: "https://www.spp.gov.cn/spp/zdgz/202109/t20210924_530777.shtml",
  },
  {
    date: "2022-11-11",
    text: "The FTX exchange files for bankruptcy.",
    link: "https://www.engadget.com/ftx-bankruptcy-ceo-sam-bankman-fried-resigns-155552534.html",
  },
  {
    date: "2023-08-29",
    text: "A US court overturns the refusal of a fund that would hold bitcoin.",
    link: "https://media.cadc.uscourts.gov/opinions/docs/2023/08/22-1142-2014527.pdf",
  },
  {
    date: "2023-11-21",
    text: "The Binance exchange and its founder plead guilty to US charges.",
    link: "https://www.justice.gov/opa/pr/binance-and-ceo-plead-guilty-federal-charges-4b-resolution",
  },
  {
    date: "2024-01-10",
    text: "The US approves funds that hold bitcoin and trade like shares.",
    link: "https://www.sec.gov/news/statement/gensler-statement-spot-bitcoin-011023",
  },
  { date: "2024-03-14", text: "England’s High Court declares that Craig Wright is not Satoshi Nakamoto.", link: "https://caselaw.nationalarchives.gov.uk/ewhc/ch/2024/1198" },
  {
    date: "2024-07-05",
    text: "Mt. Gox begins repaying its customers, ten years on.",
    link: "https://www.theblock.co/post/303614/mt-gox-starts-making-repayment-in-bitcoin-and-bitcoin-cash-trustee",
  },
  { date: "2025-01-21", text: "Ross Ulbricht is pardoned by the US president.", link: "https://www.justice.gov/pardon/media/1386096/dl" },
  { date: "2025-01-29", text: "El Salvador makes accepting bitcoin voluntary.", link: "https://dig.watch/updates/el-salvador-removes-bitcoin-mandate" },
  {
    date: "2025-03-06",
    text: "A US order sets up a Strategic Bitcoin Reserve.",
    link: "https://www.whitehouse.gov/presidential-actions/2025/03/establishment-of-the-strategic-bitcoin-reserve-and-united-states-digital-asset-stockpile/",
  },
];
