use std::time::Duration;

use clap::{crate_name, Arg, ArgAction, Command};
use qkwifilock::wifi::{MACAddr, NMWiFiService, WiFiService};
use qkwifilock::security::wifi_bind::{WiFiBind, WiFiBindService};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cmd = Command::new(crate_name!())
        .arg(
            Arg::new("lock-connected")
                .short('L')
                .long("lock-connected")
                .required(false)
        )
        .arg(
            Arg::new("list-access-points")
                .short('l')
                .long("list-access-points")
                .required(false)
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("scan-cooldown")
                .short('r')
                .long("scan-cooldown")
                .required(false)
                .long_help("Scan interval in msec")
                .default_value("1000")
                .value_parser(clap::value_parser!(u64).range(1..))
        );

    let m = cmd.get_matches();
    
    let cooldown = *m.get_one::<u64>("scan-cooldown")
        .expect("cooldown value should always present");

    let nmser = NMWiFiService::try_new().await?;

    let (mut wbs, rx) = WiFiBindService::new(Box::new(nmser), Duration::new(5, 0), Duration::new(10, 0));

    wbs.bind_active(WiFiBind {
        ssid: None,
        bssid: Some(MACAddr::try_from("7C:03:D8:91:A0:E3").unwrap())
    })?;

    for e in rx {
        println!("{}", e);
    }

    Ok(())
}
