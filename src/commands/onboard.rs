use anyhow::Result;

pub fn execute() -> Result<()> {
    println!("┌──────────────────────────────────────────────────────────┐");
    println!("│  Welcome to dexpaprika-cli!                             │");
    println!("│  Free DEX data from your terminal                       │");
    println!("└──────────────────────────────────────────────────────────┘");
    println!();
    println!("  Free tier: no API key, no credit card, just start querying.");
    println!();
    println!("  Quick start:");
    println!("    dexpaprika-cli pools ethereum             # top pools on Ethereum");
    println!("    dexpaprika-cli token ethereum 0xc02a...   # token details");
    println!("    dexpaprika-cli stream ethereum 0xc02a...  # real-time prices");
    println!();
    println!("  Explore:");
    println!("    dexpaprika-cli networks                   # all supported chains");
    println!("    dexpaprika-cli stats                      # ecosystem overview");
    println!("    dexpaprika-cli search uniswap             # search everything");
    println!();
    println!("  Optional API key:");
    println!("    Not needed to start. A free key raises both the credit allowance");
    println!("    and the per-minute limit, and the prices command needs one.");
    println!("    Get a free key at https://console.dexpaprika.com");
    println!("      dexpaprika-cli config set-key    # prompts for the key, validates, stores it");
    println!("      dexpaprika-cli config show       # what the API makes of it");
    println!("    Or set DEXPAPRIKA_API_KEY. Send the key on its own, nothing in front of it.");
    println!();
    println!("  Good to know:");
    println!("    Free and paid plans are available;");
    println!("    see https://dexpaprika.com/api/pricing for the current quotas.");
    println!("    Streaming is metered like REST: one delivered update = one credit.");
    println!("    Commercial use requires attribution with a do-follow link.");
    println!("    Run dexpaprika-cli attribution for copy-paste snippets.");
    println!();
    println!("  Need higher limits, SLA, or enterprise support?");
    println!("    support@coinpaprika.com");
    println!();
    println!("  Links:");
    println!("    API docs:  https://api.dexpaprika.com");
    println!("    Docs:      https://docs.dexpaprika.com");
    println!("    GitHub:    https://github.com/coinpaprika/dexpaprika-cli");
    println!();
    println!("  If the CLI saves you time, a star on GitHub helps other developers find it.");
    println!();

    Ok(())
}
