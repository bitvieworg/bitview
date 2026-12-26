# Bitview

Ask Claude about Bitcoin and get answers from real data. The data comes from [Bitview](https://bitview.space), a free, open-source server. Bitview works it out from its own full copy of the Bitcoin blockchain, the public record of every payment.

You can ask about blocks, transactions, addresses, fees and mining. You can also ask about market measures such as price, realized price and MVRV. From 2015 on, the US dollar price is estimated from the blockchain itself.

## Install

```
claude plugin marketplace add bitvieworg/bitview#prod --sparse .claude-plugin plugins
claude plugin install bitview@bitview
```

## Try asking

- **"What happened in Bitcoin block 840,000?"** A block is a batch of payments. Claude tells you when it was added, how many payments it holds and who added it.
- **"What fee should I pay to send bitcoin right now?"** Claude gives current rates for faster and slower payments.
- **"What is Bitcoin's realized price, and is the market price above or below it?"** Realized price is the average of what each coin was worth when it last moved.

## What it adds

- **The `bitview` skill.** It is a guide that shows Claude how to read Bitview's data and avoid common mistakes.
- **The `bitview` MCP server.** MCP is a way for Claude to use outside tools. The server is at `https://bitview.space/mcp`. Its tools only read data.

## What it runs and sends

The plugin runs no code on your computer.

When Claude uses Bitview, it sends requests to `bitview.space` over HTTPS, an encrypted connection. A request holds only what is being looked up, such as a date or an address. You need no account, API key or password.

- Bitview's own logs record what was asked, not who asked. They hold no IP address and no browser details.
- The last 1,000 requests are public. Anyone can see what was looked up, including an address.
- Cloudflare handles every connection to Bitview. It keeps each request for about a month, with your IP address and browser details.

Read the full [privacy policy](https://bitview.space/privacy/).

## If something fails

In Claude Code, type `/mcp` to check that `bitview` is connected, and reconnect it there. If it still fails, email support@bitview.space with what you asked and when.

## Source

The code is at <https://github.com/bitvieworg/bitview>, under the MIT license. The skill and the plugin's settings file are generated there.

Support: support@bitview.space
