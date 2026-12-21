use anyhow::{bail, Context, Result};
use futures::StreamExt;
use reqwest_eventsource::{Event, EventSource};
use serde::{Deserialize, Serialize};

use crate::client::ApiClient;
use crate::output::OutputFormat;

/// Raw `token_price` SSE payload. Wire field names are mapped to readable
/// CLI struct names via serde renames.
#[derive(Debug, Deserialize)]
pub struct RawStreamEvent {
    pub address: String,
    pub chain: String,
    #[serde(rename = "price")]
    pub price_usd: String,
    pub timestamp: i64,
    /// Block time of the newest swap or reserve update behind the price.
    #[serde(default)]
    pub block_timestamp: Option<i64>,
    /// When the price was computed. The server has sent this as
    /// `timestamp_price` and now sends the deprecated `token_price`. Every time
    /// field but `timestamp` is optional, so dropping one cannot stop the stream.
    #[serde(default)]
    pub timestamp_price: Option<i64>,
    #[serde(default)]
    pub token_price: Option<i64>,
}

/// CLI-facing event with readable field names.
#[derive(Debug, Serialize)]
pub struct StreamEvent {
    pub address: String,
    pub chain: String,
    pub price_usd: String,
    pub timestamp: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_timestamp: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_timestamp: Option<i64>,
}

impl From<RawStreamEvent> for StreamEvent {
    fn from(raw: RawStreamEvent) -> Self {
        Self {
            address: raw.address,
            chain: raw.chain,
            price_usd: raw.price_usd,
            timestamp: raw.timestamp,
            block_timestamp: raw.block_timestamp,
            price_timestamp: raw.timestamp_price.or(raw.token_price),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct StreamToken {
    chain: String,
    address: String,
    method: String,
}

/// Hard cap on subscriptions in a POST body. The server enforces the same
/// value and rejects oversized batches with HTTP 400.
const MAX_SUBSCRIPTIONS_PER_POST: usize = 25;

pub async fn execute(
    client: &ApiClient,
    network: Option<&str>,
    token_address: Option<&str>,
    tokens_file: Option<&str>,
    limit: Option<usize>,
    output: OutputFormat,
) -> Result<()> {
    // --limit 0 means emit nothing
    if limit == Some(0) {
        return Ok(());
    }

    if tokens_file.is_some() && (network.is_some() || token_address.is_some()) {
        bail!("Cannot use both <network> <token_address> and --tokens <file>. Pick one.");
    }

    if let Some(file) = tokens_file {
        stream_multi(client, file, limit, output).await
    } else {
        match (network, token_address) {
            (Some(net), Some(addr)) => stream_single(client, net, addr, limit, output).await,
            _ => bail!("Provide either <network> <token_address> or --tokens <file.json>"),
        }
    }
}

async fn stream_single(
    client: &ApiClient,
    network: &str,
    address: &str,
    limit: Option<usize>,
    output: OutputFormat,
) -> Result<()> {
    let url = price_stream_url(network, address)?;

    // EventSource::get cannot carry headers, so build the request first and let
    // the client attach the key when one is configured.
    let mut es = EventSource::new(client.authorize(client.http_client().get(url)))?;
    let mut count = 0usize;

    loop {
        tokio::select! {
            event = es.next() => {
                match event {
                    Some(Ok(Event::Message(msg))) => {
                        // Skip ping/warning/error events; only handle token_price.
                        // EventSource has already parsed the event type for us.
                        if msg.event != "token_price" {
                            continue;
                        }
                        match serde_json::from_str::<RawStreamEvent>(&msg.data) {
                            Ok(raw) => {
                                let data = StreamEvent::from(raw);
                                crate::output::stream::print_stream_event(&data, output);
                                count += 1;
                                if let Some(lim) = limit {
                                    if count >= lim { break; }
                                }
                            }
                            Err(e) => {
                                eprintln!("Parse error: {e}");
                            }
                        }
                    }
                    Some(Ok(Event::Open)) => {}
                    Some(Err(reqwest_eventsource::Error::InvalidStatusCode(status, resp))) => {
                        let body = resp.text().await.unwrap_or_default();
                        bail!("{}", crate::client::stream_refusal(status, &body));
                    }
                    Some(Err(e)) => {
                        bail!("Stream error: {e}");
                    }
                    None => break,
                }
            }
            _ = tokio::signal::ctrl_c() => {
                break;
            }
        }
    }

    Ok(())
}

/// The single-token price stream URL. Network and address are validated like
/// the REST ids and then added through the URL's own query builder, so an `&`,
/// `=` or `#` in a value stays part of that value instead of adding or cutting
/// off query parameters.
fn price_stream_url(network: &str, address: &str) -> Result<reqwest::Url> {
    let network = crate::ids::network(network)?;
    crate::ids::check_address(address, "token address")?;
    let mut url = reqwest::Url::parse(PRICE_STREAM_URL)?;
    url.query_pairs_mut()
        .append_pair("method", "token_price")
        .append_pair("chain", &network)
        .append_pair("address", address);
    Ok(url)
}

const PRICE_STREAM_URL: &str = "https://streaming.dexpaprika.com/sse/prices";

async fn stream_multi(
    client: &ApiClient,
    file_path: &str,
    limit: Option<usize>,
    output: OutputFormat,
) -> Result<()> {
    let content = std::fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {file_path}"))?;
    let user_tokens: Vec<serde_json::Value> = serde_json::from_str(&content).map_err(|e| {
        anyhow::anyhow!(
            "Invalid JSON in {file_path}: {e}\n\n\
             Expected format: [{{\n  \
               \"chain\": \"ethereum\",\n  \
               \"address\": \"0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2\"\n\
             }}]"
        )
    })?;

    if user_tokens.is_empty() {
        bail!("Token list in {file_path} is empty. Add at least one token.");
    }

    let tokens: Vec<StreamToken> = user_tokens
        .iter()
        .map(|t| StreamToken {
            chain: t
                .get("chain")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            address: t
                .get("address")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            method: "token_price".to_string(),
        })
        .collect();

    for (i, tok) in tokens.iter().enumerate() {
        if tok.chain.is_empty() || tok.address.is_empty() {
            bail!(
                "Token at index {i} is missing \"chain\" or \"address\".\n\n\
                 Expected format: {{\"chain\": \"ethereum\", \"address\": \"0x...\"}}"
            );
        }
    }

    if tokens.len() > MAX_SUBSCRIPTIONS_PER_POST {
        bail!(
            "Maximum {MAX_SUBSCRIPTIONS_PER_POST} tokens per POST stream. \
             You specified {}. Open multiple parallel streams if you need more \
             (up to 10 concurrent SSE streams per IP).",
            tokens.len()
        );
    }

    let body = serde_json::to_string(&tokens)?;

    let resp = client
        .authorize(
            client
                .http_client()
                .post(PRICE_STREAM_URL)
                .header("Accept", "text/event-stream")
                .header("Content-Type", "application/json"),
        )
        .body(body)
        .send()
        .await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        bail!("{}", crate::client::stream_refusal(status, &body));
    }

    let mut stream = resp.bytes_stream();
    let mut count = 0usize;
    let mut buffer = String::new();

    loop {
        tokio::select! {
            chunk = stream.next() => {
                match chunk {
                    Some(Ok(bytes)) => {
                        buffer.push_str(&String::from_utf8_lossy(&bytes));
                        // SSE messages are separated by a blank line. Buffer one
                        // message at a time, then dispatch on the parsed event
                        // type. Both `event:`/`data:` line orderings are valid
                        // and the server has emitted either during rollout, so
                        // a naive line-by-line parser would silently mis-dispatch.
                        while let Some(boundary) = buffer.find("\n\n") {
                            let message = buffer[..boundary].to_string();
                            buffer.drain(..boundary + 2);
                            if let Some(event) = parse_token_price_message(&message) {
                                crate::output::stream::print_stream_event(&event, output);
                                count += 1;
                                if let Some(lim) = limit {
                                    if count >= lim { return Ok(()); }
                                }
                            }
                        }
                    }
                    Some(Err(e)) => {
                        bail!("Stream error: {e}");
                    }
                    None => break,
                }
            }
            _ = tokio::signal::ctrl_c() => {
                break;
            }
        }
    }

    Ok(())
}

/// Parse one buffered SSE message into a `StreamEvent`. Returns `None` for
/// non-`token_price` events (ping, warning, error) or malformed payloads.
fn parse_token_price_message(message: &str) -> Option<StreamEvent> {
    let mut event_name: Option<&str> = None;
    let mut data: Option<&str> = None;

    for line in message.lines() {
        if let Some(rest) = line.strip_prefix("event:") {
            event_name = Some(rest.trim());
        } else if let Some(rest) = line.strip_prefix("data:") {
            data = Some(rest.trim_start());
        }
    }

    if event_name != Some("token_price") {
        return None;
    }
    let data = data?;
    serde_json::from_str::<RawStreamEvent>(data)
        .ok()
        .map(StreamEvent::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(url: &reqwest::Url) -> Vec<(String, String)> {
        url.query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect()
    }

    /// Captured from `/sse/prices` on 2026-12-21.
    const LIVE_EVENT: &str = r#"{"address":"0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2","chain":"ethereum","price":"1483.610381877589","timestamp":1797891964,"block_timestamp":1797891959,"token_price":1797891964}"#;

    #[test]
    fn the_live_price_event_parses() {
        let event = StreamEvent::from(serde_json::from_str::<RawStreamEvent>(LIVE_EVENT).unwrap());
        assert_eq!(event.price_usd, "1483.610381877589");
        assert_eq!(event.block_timestamp, Some(1_797_891_959));
        assert_eq!(event.price_timestamp, Some(1_797_891_964));
    }

    #[test]
    fn a_price_event_needs_no_time_field_but_timestamp() {
        // The older shape, and the one left once `token_price` is gone.
        let old =
            r#"{"address":"0xa","chain":"ethereum","price":"1","timestamp":2,"timestamp_price":1}"#;
        let next = r#"{"address":"0xa","chain":"ethereum","price":"1","timestamp":2}"#;
        let old = StreamEvent::from(serde_json::from_str::<RawStreamEvent>(old).unwrap());
        assert_eq!(old.price_timestamp, Some(1));
        let next = StreamEvent::from(serde_json::from_str::<RawStreamEvent>(next).unwrap());
        assert_eq!(
            serde_json::to_string(&next).unwrap(),
            r#"{"address":"0xa","chain":"ethereum","price_usd":"1","timestamp":2}"#
        );
    }

    #[test]
    fn an_ampersand_in_the_address_cannot_add_a_parameter() {
        let url = price_stream_url("ethereum", "0xReal&method=token_reserves").unwrap();
        assert_eq!(
            pairs(&url),
            vec![
                ("method".into(), "token_price".into()),
                ("chain".into(), "ethereum".into()),
                ("address".into(), "0xReal&method=token_reserves".into()),
            ]
        );
        assert!(url.fragment().is_none());
    }

    #[test]
    fn a_hash_or_bad_network_is_refused_before_connecting() {
        assert!(price_stream_url("ethereum", "0xReal#ignored-fragment").is_err());
        assert!(price_stream_url("ethereum&method=x", "0xReal").is_err());
        assert!(price_stream_url("ethereum", "../../usage").is_err());
    }

    #[test]
    fn a_real_token_streams_as_before() {
        let url =
            price_stream_url("ethereum", "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2").unwrap();
        assert_eq!(
            url.as_str(),
            "https://streaming.dexpaprika.com/sse/prices?method=token_price&chain=ethereum&address=0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2"
        );
    }
}
