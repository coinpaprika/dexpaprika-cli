# dexpaprika-cli

> For agents: `curl -sSL https://raw.githubusercontent.com/coinpaprika/dexpaprika-cli/main/install.sh | sh`

DEX data from your terminal. Pools, tokens, on-chain trades across 35 chains.
Free tier: no API key, no credit card, just start querying.

![Terminal recording: dexpaprika-cli lists the top five pools on Base, then streams five live WETH prices on Ethereum](https://raw.githubusercontent.com/coinpaprika/dexpaprika-cli/main/assets/demo.gif)

## Quick start

```bash
# Install
curl -sSL https://raw.githubusercontent.com/coinpaprika/dexpaprika-cli/main/install.sh | sh

# Try it
dexpaprika-cli pools ethereum
dexpaprika-cli token ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2
dexpaprika-cli search uniswap
```

The installer checks the archive against the `SHA256SUMS` file published with the
same release and refuses to install on a mismatch or when the file is missing.
To verify by hand, download both from the
[releases page](https://github.com/coinpaprika/dexpaprika-cli/releases) and run
`sha256sum -c SHA256SUMS --ignore-missing` (`shasum -a 256 -c` on macOS).

## No setup required

No API key, no registration to start. The free tier is keyless, with data delayed up to 60 seconds, and a free key raises both the monthly quota and the per-minute rate. Paid plans are real-time: Dev is $30/month at 120/minute and Pro is $99/month at 500/minute. Monthly quotas change, so read the current figures from [pricing](https://dexpaprika.com/api/pricing).
Streaming is metered the same way as REST: each delivered update counts as one credit. Commercial use requires attribution (do-follow link).

Need higher limits or SLA? Contact support@coinpaprika.com

## Optional API key

**The CLI works without a key.** Nothing above needs one. The one exception is `prices`, which needs an API key; a free key from [console.dexpaprika.com](https://console.dexpaprika.com) is enough, on the same default host.

A free key raises both the credit allowance and the per-minute limit: keyless
runs at 15 requests a minute and a registered key at 30. Reach for one when you
are hitting either ceiling. Current figures:
[rate limits](https://docs.dexpaprika.com/knowledge-base/rate-limits).

```bash
dexpaprika-cli config set-key     # prompts for the key (input hidden), validates it, stores it
dexpaprika-cli config show        # which key is in use and what the API makes of it
dexpaprika-cli config delete      # forget it and go back to keyless
```

`config set-key` reads the key from stdin when it is not run in a terminal, so a
script can do `dexpaprika-cli config set-key < keyfile`. For a single run, set
`DEXPAPRIKA_API_KEY`, or point `--api-key-file` or `DEXPAPRIKA_API_KEY_FILE` at a
file holding the key.

`--api-key <KEY>` and `config set-key <KEY>` still work, but a key on the command
line stays in your shell history and is visible to every user on the machine in
the process list, so the CLI prints a warning when it gets one there.

Precedence is `--api-key`, then `--api-key-file`, then `DEXPAPRIKA_API_KEY`, then
`DEXPAPRIKA_API_KEY_FILE`, then the stored config, then keyless.

**Dev, Pro and Enterprise keys use `https://api-pro.dexpaprika.com`.** Set
`DEXPAPRIKA_API_BASE_URL=https://api-pro.dexpaprika.com`, or pass `--base-url`
on any command. The CLI never picks the host from the key; `config show` prints
the host in use and says so when a paid key is pointed at the free one.

**Send the key on its own as the whole `Authorization` value.** Nothing in
front of it.

`config set-key` checks the key against `/usage` before storing it, and refuses
to save one the API rejects. That is deliberate: on the data endpoints a key the
API cannot read is ignored rather than rejected, returning `200` with real data
while quietly serving you the keyless tier, so a broken key otherwise looks
exactly like a working one. `/usage` is the only endpoint that reports the truth.

The stored file is `~/.dexpaprika/config.json`, created `0600` in a `0700`
directory.

## All commands

| Command | Description | Example |
|---------|-------------|---------|
| `stats` | Ecosystem overview | `dexpaprika-cli stats` |
| `networks` | List all chains | `dexpaprika-cli networks` |
| `dexes` | DEXes on a network | `dexpaprika-cli dexes ethereum` |
| `pools` | Top pools on a network | `dexpaprika-cli pools ethereum --limit 5` |
| `pool-filter` | Filter pools by volume, liquidity, txns, price change | `dexpaprika-cli pool-filter ethereum --price-change-24h-max -20` |
| `pool` | Pool details | `dexpaprika-cli pool ethereum 0x88e6...` |
| `dex-pools` | Pools on a specific DEX | `dexpaprika-cli dex-pools ethereum uniswap_v3 --limit 5` |
| `transactions` | Recent pool transactions (Dev or Pro plan) | `dexpaprika-cli transactions ethereum 0x88e6...` |
| `pool-ohlcv` | Pool OHLCV data | `dexpaprika-cli pool-ohlcv ethereum 0x88e6... --start -24h --interval 1h` |
| `pool-indicator` | Technical indicator for a pool (rsi, ema, macd, bbands, vwap) | `dexpaprika-cli pool-indicator ethereum 0x88e6... --indicator rsi --interval 1h` |
| `token` | Token details | `dexpaprika-cli token ethereum 0xc02a...` |
| `token-ohlcv` | Token OHLCV data (Dev or Pro plan) | `dexpaprika-cli token-ohlcv ethereum 0xc02a... --start -24h --interval 1h` |
| `token-indicator` | Technical indicator for a token (Dev or Pro plan) | `dexpaprika-cli token-indicator ethereum 0xc02a... --indicator rsi --interval 1h` |
| `token-pools` | Pools containing a token | `dexpaprika-cli token-pools ethereum 0xc02a...` |
| `prices` | Batch token prices (needs an API key; a free key works) | `dexpaprika-cli prices ethereum --tokens 0xc02a...,0xdac1...` |
| `search` | Search everything | `dexpaprika-cli search uniswap` |
| `stream` | SSE token price stream | `dexpaprika-cli stream ethereum 0xc02a...` |
| `stream-reserves` | SSE pool/token reserve stream | `dexpaprika-cli stream-reserves ethereum 0x88e6... --method pool_reserves` |
| `status` | API health check | `dexpaprika-cli status` |
| `attribution` | Attribution snippets | `dexpaprika-cli attribution` |
| `onboard` | Welcome & quick start | `dexpaprika-cli onboard` |
| `shell` | Interactive REPL | `dexpaprika-cli shell` |

## DEX pools

`dex-pools` lists the pools of one DEX. The DEX id is the positional argument, exactly as
before, and you can get the valid ids from `dexpaprika-cli dexes <network>`. Pass the id
column, which is matched case-insensitively. Passing a display name like "Uniswap V3"
returns an empty list rather than an error, so an empty result usually means a name went in
where an id belonged.

```bash
# First page
dexpaprika-cli dex-pools ethereum uniswap_v3 --limit 5

# Next page: pass the next_cursor printed under the table
dexpaprika-cli dex-pools ethereum uniswap_v3 --limit 5 --cursor eyJjaGFpbiI6ImV0aGVyZXVtIi...
```

Results are cursor-paginated, so there is no `--page` flag on this command. The table prints
`next_cursor` when more results are available; feed it back through `--cursor`.

Paging past the first page needs an API key; a free key reads 5 pages per search, and Dev, Pro
and Enterprise read every page. Without a key, the `next_cursor` line above says so. Keep the other
flags the same from page to page, because a cursor only works with the query that issued it. Set one with `dexpaprika-cli config set-key` (it prompts for the
key) or the `DEXPAPRIKA_API_KEY` environment variable.

## Price change windows

`pool-filter` bounds five price-change windows, and both `pools` and `pool-filter` can sort by any of them. Values are percentages, so a max of -20 reads as "down 20% or more":

```bash
# Pools down 20% or more over 24h
dexpaprika-cli pool-filter ethereum --price-change-24h-max -20 --limit 5

# Pools up 100% or more over 48h, sorted by that same window
dexpaprika-cli pool-filter ethereum --price-change-48h-min 100 --sort-by price_change_percentage_48h

# Pools up 50% or more in the last hour, sorted by that same hour
dexpaprika-cli pool-filter ethereum --price-change-1h-min 50 --sort-by price_change_percentage_1h

# The short windows on the sort side
dexpaprika-cli --output json pools ethereum --order-by price_change_percentage_5m --sort desc
```

The ten bounds are `--price-change-{24h,48h,6h,1h,5m}-{min,max}`. Tables carry the 24h change, so ask for `--output json` when you want the 48h, 6h, 1h and 5m numbers back.

Only the 48h, 6h, 1h and 5m windows are pools-only. The token endpoint rejects those four as sort fields and quietly ignores them as bounds, which is the nastier half: an ignored bound comes back `200` with the unfiltered page. The 24h window works on both sides, so `top-tokens` sorts by it and `filter-tokens` takes `--price-change-24h-min` and `--price-change-24h-max`.

## OHLCV history

`--start` and `--end` take an offset back from now (`-24h`, `-7d`, `-90m`) as well as a unix timestamp, RFC3339 or `yyyy-mm-dd`.

```bash
dexpaprika-cli pool-ohlcv ethereum 0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640 --start -24h --interval 1h --limit 24
```

How far back you can go and how fine the candles can be depends on your plan. Without a key: the last 24 hours at `1h`, `6h`, `12h` and `24h`. A [free key](https://console.dexpaprika.com) opens 7 days at `10m` and longer; Dev 30 days at every interval; Pro unlimited. A request outside your plan is answered with `403` and a message naming the plan that lifts the limit. Full table: [OHLCV limits by plan](https://docs.dexpaprika.com/knowledge-base/rate-limits#ohlcv-limits-by-plan). The default `--interval` is `24h`, so ask for `1h` when you want more than one candle a day.

`token-ohlcv` returns the same candle shape, but priced in USD for the token itself: a volume-weighted price across every pool it trades in on that network, with volume the USD traded across all of them. It needs a Dev, Pro or Enterprise plan; keyless and a free key get `403` naming the plan that unlocks it, and Dev history covers the last 30 days. Point the CLI at `https://api-pro.dexpaprika.com` first (see [Optional API key](#optional-api-key)). There is no `--inversed` on this command, since a token has no second leg to invert against. [Docs: get OHLCV data for a token](https://docs.dexpaprika.com/api-reference/tokens/get-ohlcv-data-for-a-token).

```bash
dexpaprika-cli token-ohlcv ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2 --start -24h --interval 1h --limit 24
```

## Technical indicators

`pool-indicator` and `token-indicator` compute rsi, ema, macd, bbands or vwap over a pool's or
token's candles. `--indicator` is required; everything else is optional, and the CLI sends only
the flags you set. There is no default for `--interval` or `--limit` here: a request without them
gets the server's own default rather than a number this CLI would have to keep in sync.

```bash
dexpaprika-cli pool-indicator ethereum 0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640 --indicator rsi --interval 1h --start -6h
dexpaprika-cli pool-indicator ethereum 0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640 --indicator macd --interval 1h --fast-period 12 --slow-period 26 --signal-period 9
dexpaprika-cli pool-indicator ethereum 0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640 --indicator bbands --interval 1h --period 20 --std-dev 2
```

Each indicator takes its own parameters, and the API refuses one that belongs to a different
indicator (`--indicator rsi --fast-period 3` is a `400`), so only pass what the chosen indicator
accepts:

- `rsi`, `ema`, `vwap`: `--period` (rsi default 14, ema default 20, vwap default 14)
- `macd`: `--fast-period` (default 12), `--slow-period` (default 26, must be greater than
  `--fast-period`), `--signal-period` (default 9); no `--period`
- `bbands`: `--period` (default 20), `--std-dev` (default 2, max 10)

The table shows the timestamp plus the columns the chosen indicator actually returns: a single
`value` for rsi/ema/vwap, `MACD`/`Signal`/`Histogram` for macd, `Upper`/`Middle`/`Lower` for bbands.
`--output json` passes the API response straight through.

`--start`, `--end` and `--cursor` work the same way as `pool-ohlcv`'s: an offset back from now
(`-6h`, `-7d`), a unix timestamp, RFC3339 or `yyyy-mm-dd`, and a `cursor` taken from the previous
page's `next_cursor`. Do not combine `--cursor` with `--start`; a cursor already encodes where to
resume.

Pool indicators are available on every plan, with the same interval and history limits as
`pool-ohlcv` (see [OHLCV history](#ohlcv-history) above). Token indicators need a Dev, Pro or
Enterprise plan; keyless and a free key get `403` naming the plan, the same way `token-ohlcv`
does. Point the CLI at `https://api-pro.dexpaprika.com` for a paid key (see
[Optional API key](#optional-api-key)). Current limits:
[rate limits](https://docs.dexpaprika.com/knowledge-base/rate-limits) ·
[pricing](https://dexpaprika.com/api/pricing). Docs:
[pool indicator](https://docs.dexpaprika.com/api-reference/pools/get-a-technical-indicator-for-a-pool) ·
[token indicator](https://docs.dexpaprika.com/api-reference/tokens/get-a-technical-indicator-for-a-token) ·
[tutorial](https://docs.dexpaprika.com/tutorials/technical-indicators).

```bash
dexpaprika-cli token-indicator ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2 --indicator rsi --interval 1h --start -6h
```

## Time filters

`--from` and `--to` on `transactions`, and `--created-after` and `--created-before` on `pool-filter` and `filter-tokens`, take the same shapes as `--start`: an offset back from now (`-1h`, `-24h`, `-7d`), a unix timestamp, RFC3339 or `yyyy-mm-dd`.

```bash
dexpaprika-cli transactions ethereum 0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640 --from -1h
dexpaprika-cli pool-filter solana --created-after -24h --sort-by created_at
```

Without a Dev plan or higher, `pools`, `dex-pools`, `token-pools`, `pool-filter`, `top-tokens` and `filter-tokens` leave out pools and tokens created in the last hour, so a `--created-after` window shorter than an hour, or the pools of a token launched in the last hour, come back empty. `pool` and `token` answer at any age. Dev, Pro and Enterprise keys on `api-pro.dexpaprika.com` see them as they're indexed. Details: https://docs.dexpaprika.com/knowledge-base/rate-limits#search-freshness

## Streaming

SSE price feeds. Updates are swap-driven, pushed when a swap moves the price, not on a fixed cadence and not per block.

Keyless streaming covers price streams on 35 showcase tokens. A free API key opens streaming for any token. Either way you get up to 10 concurrent streams per IP and 25 subscriptions per POST connection. A token outside that set is refused at connect time with `403` and an `error` of `preview_only`, so you find out immediately rather than by waiting. Match on the `error` field, not the message text. A showcase token that connects `200` and then sits quiet is not a fault: updates are pushed only when a swap moves the price, and a thinly traded asset can go minutes without one.

```bash
# Single token
dexpaprika-cli stream ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2

# Multiple tokens from file
dexpaprika-cli stream --tokens watchlist.json --limit 100

# Stop after N events
dexpaprika-cli stream ethereum 0xc02a... --limit 50
```

## Streaming reserves

`stream-reserves` tails reserve changes over SSE, emitted when a swap moves a pool's reserves. It needs a free API
key from [console.dexpaprika.com](https://console.dexpaprika.com) (see [Optional API key](#optional-api-key) above); keyless, the
stream is refused with `403` and `preview_only`. Two methods, each with its own event:

- `pool_reserves`: one pool. Emits a `pool_reserves` event with a nested `tokens`
  array plus `timestamp` and `block_timestamp`.
- `token_reserves`: one token across every pool that holds it (high volume on
  majors like USDC). Emits a `token_reserves` event with a single flat token plus
  `updated_at` and `timestamp`.

```bash
# One pool
dexpaprika-cli stream-reserves ethereum 0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640 --method pool_reserves

# One token across all its pools, with a correlation id echoed on every event
dexpaprika-cli stream-reserves ethereum 0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48 \
  --method token_reserves --request-id 7 --limit 10

# Many targets from a file
dexpaprika-cli stream-reserves --subscriptions reserves.json
```

Pass `--request-id <0..4294967295>` (single stream) or a per-entry `request_id`
in the subscriptions file (multi stream) to correlate events; it is echoed back on
each data event and defaults to the array index when omitted in a file. Raw integer
fields (`reserve`, `delta`, `block`) arrive as JSON strings to preserve precision.

## Output formats

```bash
# Table (default)
dexpaprika-cli pools ethereum

# JSON with metadata
dexpaprika-cli --output json pools ethereum

# Raw JSON (no _meta wrapper, for piping)
dexpaprika-cli --output json --raw pools ethereum
```

## Calling it from an agent or a script

Pass the arguments as a list, not as one string run through a shell. When a
value taken from a web page or a token's metadata is pasted into a command
string, the shell splits it into words, and a word like `--base-url=...` is read
as a flag. Where a command string cannot be avoided, put `--` after the command
name: everything after it is data, so a smuggled flag becomes an extra argument
and the command is refused.

```bash
dexpaprika-cli --output json pool -- ethereum 0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640
```

In `dexpaprika-cli shell`, the key and the host are fixed when the shell starts
(`dexpaprika-cli --base-url https://api-pro.dexpaprika.com shell`). A line that
carries `--api-key`, `--api-key-file` or `--base-url` is ignored. Whenever a key is about to go to
a host outside dexpaprika.com, the CLI prints a warning first.

## Use it from Codex

The [CoinPaprika Skills plugin](https://github.com/coinpaprika/skills) gives Codex the full command reference for this CLI:

```bash
codex plugin marketplace add coinpaprika/skills
codex plugin add coinpaprika-skills@coinpaprika
```

## Links

- API docs: https://api.dexpaprika.com
- Documentation: https://docs.dexpaprika.com
- GitHub: https://github.com/coinpaprika/dexpaprika-cli

## More from CoinPaprika and DexPaprika

- MCP servers for AI assistants: [dexpaprika-mcp](https://github.com/coinpaprika/dexpaprika-mcp) for DEX data across 35 chains, [coinpaprika-mcp](https://github.com/coinpaprika/coinpaprika-mcp) for market data on 12,000+ coins
- Command line: dexpaprika-cli, [coinpaprika-cli](https://github.com/coinpaprika/coinpaprika-cli)
- DexPaprika SDKs: [Python](https://github.com/coinpaprika/dexpaprika-sdk-python), [TypeScript](https://github.com/coinpaprika/dexpaprika-sdk-ts), [Go](https://github.com/coinpaprika/dexpaprika-sdk-go), [PHP](https://github.com/coinpaprika/dexpaprika-sdk-php), [Rust](https://github.com/coinpaprika/dexpaprika-sdk-rust)
- CoinPaprika clients: [Node.js](https://github.com/coinpaprika/coinpaprika-api-nodejs-client), [Python](https://github.com/coinpaprika/coinpaprika-api-python-client), [Go](https://github.com/coinpaprika/coinpaprika-api-go-client), [Swift](https://github.com/coinpaprika/coinpaprika-api-swift-client), [Kotlin](https://github.com/coinpaprika/coinpaprika-api-kotlin-client), [PHP](https://github.com/coinpaprika/coinpaprika-api-php-client)
- [Claude Code skills](https://github.com/coinpaprika/skills) for both APIs

If this project saves you time, a star on GitHub helps other developers find it.
