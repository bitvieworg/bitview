# bitview_rpc

A blocking Bitcoin Core RPC `Client`: thread-safe and cheap to clone. Reads share a pool of
keep-alive connections; a transaction submission, which is never replayed, opens a connection of
its own, so it can't meet one the node closed while it sat idle (`-rpcservertimeout`, 30 s by
default).

## Usage

```rust,ignore
// Explicit endpoint and credentials
let client = Client::new("http://localhost:8332", Auth::CookieFile(cookie_path))?;
// Or resolve them like bitcoin-cli does (user/password when a password is set, else the cookie;
// a relative cookie path is inside the data directory)
let client = ConnectArgs::default().client()?;

let height = client.get_last_height()?;
let tip = client.get_best_block_hash()?;
let header = client.get_block_header_info(&tip)?;
let observation = client.fetch_mempool_state(&[])?;
```

## Failures and retries

Rejected credentials fail with `Error::RpcAuthFailed`. With cookie auth, the client re-reads the
cookie first and replays a rejected request once, only when it changed (a restarting node writes a
new one before serving RPC): the rejection ran nothing, so this covers batches and submissions too.
A read also replays once on a fresh connection when a pooled keep-alive connection dies before
answering. An unreadable cookie fails at once and names its path. A request refused by
`rpcallowip` or `rpcwhitelist` fails at once with `Error::RpcForbidden`, and so do other HTTP client
errors without a JSON-RPC answer (a wrong URL path).

A node that doesn't answer yet: a lost connection, a server error, a proxy's timeout or rate limit
(408, 429) or the node's warm-up answer, a batch whose every item answers the warm-up included. A new
client asks once and fails with `Error::NotFound` where no node answers, or `Error::NodeNotReady`
where one is there and isn't ready. After `client.insist()` single calls and batches (all of them only
read) are made again until the node answers, up to 1,000,000 times, one second apart.

A submission (`send_raw_transaction(hex, deadline)`) blocks until the node
answers or `deadline` passes, and is sent once, on a connection of its own (a pooled one the node
closed while idle can't fail it), never retried: Core's decode and policy refusals come back as
`Error::TxRejected`, and any other failure after it left leaves the outcome unknown.
