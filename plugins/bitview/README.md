# Bitview

Ask Claude about Bitcoin and get answers from real data. The data comes from [Bitview](https://bitview.space), a free, open-source server. Bitview keeps its own full copy of the Bitcoin blockchain, the public record of every payment, and works the figures out from it.

You can ask about blocks, transactions, addresses, fees and mining. You can also ask about the market, such as the price and the realized price explained below. From 2015 on, Bitview estimates the US dollar price from the blockchain itself.

## Try asking

- **"What happened in Bitcoin block 840,000?"** A block is a batch of payments. Claude tells you when it was added, how many payments it holds and which group of miners added it.
- **"What fee should I pay to send bitcoin right now?"** Claude gives current rates for faster and slower payments.
- **"What is Bitcoin's realized price, and is the market price above or below it?"** Realized price is the average of what each coin was worth when it last moved.

## What it adds

- **The `bitview` skill.** It is a guide that shows Claude how to read Bitview's data and avoid common mistakes.
- **The `bitview` MCP server.** MCP is a way for Claude to use outside tools. The server is at `https://mcp.bitview.space/`. Its tools only read data.

## What it runs and sends

The plugin runs no code on your computer.

When Claude uses Bitview, it sends requests to `bitview.space` addresses over HTTPS, an encrypted connection. A request holds only what is being looked up, such as a date or a Bitcoin address. You need no account, API key or password.

- Bitview's own logs record what was asked, not who asked. They hold no IP address and no browser details.
- The last 1,000 requests are public. Anyone can see what was looked up, including an address.
- Every connection to Bitview passes through Cloudflare, an internet company. It keeps each request for about a month, with the IP address it came from and details of the program that sent it.

Read the full [privacy policy](https://bitview.space/privacy/).

## If something fails

Check in Claude that the `bitview` server is connected, and reconnect it if it is not. If it still fails, email support@bitview.space with what you asked and when.

## Source

The code is at <https://github.com/bitvieworg/bitview>, under the MIT license.

Support: support@bitview.space
