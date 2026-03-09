use clap::Parser;
use ipnetwork::IpNetwork;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::Semaphore;
use tokio::sync::mpsc;
use tokio::time::timeout;

#[derive(Parser)]
#[command(name = "NetScanner")]
#[command(about = "Scan local network to find active hosts", long_about = None)]
struct Cli {
    // Target network in CIDR notation
    network: String,

    // List of ports to scan
    #[arg(short, long, default_value = "80")]
    ports: String,

    // Maximum concurrent scans
    #[arg(long, default_value_t = 100)]
    concurrency: usize,
}

// Check if host is alive using TCP probes on 80 and 443
async fn is_host_alive(ip: std::net::IpAddr, timeout_ms: u64) -> bool {
    let ports = [80, 443];

    for port in ports {
        let addr = std::net::SocketAddr::new(ip, port);

        if timeout(Duration::from_millis(timeout_ms), TcpStream::connect(addr))
            .await
            .is_ok()
        {
            return true;
        }
    }
    false
}

// Parse port ranges like "22,80,443,8000-8010"
fn parse_ports(input: &str) -> Vec<u16> {
    let mut ports = Vec::new();

    for part in input.split(',') {
        if part.contains('-') {
            let range: Vec<&str> = part.split('-').collect();
            let start: u16 = range[0].parse().expect("Invalid start port");
            let end: u16 = range[1].parse().expect("Invalid end port");

            for p in start..=end {
                ports.push(p);
            }
        } else {
            ports.push(part.parse().expect("Invalid port"));
        }
    }

    ports
}

// Map port numbers to common service names
fn detect_service(port: u16) -> &'static str {
    match port {
        21 => "FTP",
        22 => "SSH",
        23 => "Telnet",
        25 => "SMTP",
        53 => "DNS",
        80 => "HTTP",
        110 => "POP3",
        143 => "IMAP",
        443 => "HTTPS",
        3306 => "MySQL",
        3389 => "RDP",
        8080 => "HTTP-ALT",
        _ => "Unknown",
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let semaphore = Arc::new(Semaphore::new(cli.concurrency));
    let ports = parse_ports(&cli.ports);
    let network: IpNetwork = cli.network.parse().expect("Invalid network");
    let timeout_ms = 200;

    // --- Channel for output ---
    let (tx, mut rx) = mpsc::channel(1000);
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            println!("{}", msg);
        }
    });

    // --- Step 1: Host Discovery ---
    let mut discovery_handles = vec![];
    for ip in network.iter() {
        let ip_copy = ip;
        let semaphore = semaphore.clone();
        let tx = tx.clone();
        let timeout_ms = timeout_ms;

        // Spawn a task for each IP to check if alive
        let handle = tokio::spawn(async move {
            let _permit = semaphore.acquire().await.unwrap(); // concurrency limit
            if is_host_alive(ip_copy, timeout_ms).await {
                let _ = tx.send(format!("Host alive: {}", ip_copy)).await;
                Some(ip_copy)
            } else {
                None
            }
        });
        discovery_handles.push(handle);
    }

    // Wait for all host discovery tasks and collect live hosts
    let mut live_hosts = Vec::new();
    for handle in discovery_handles {
        if let Ok(Some(ip)) = handle.await {
            live_hosts.push(ip);
        }
    }

    // --- Step 2: Port Scanning on Live Hosts ---
    let mut scan_handles = vec![];
    for ip in &live_hosts {
        for port in &ports {
            let addr = std::net::SocketAddr::new(*ip, *port);
            let semaphore = semaphore.clone();
            let tx = tx.clone();
            let timeout_ms = timeout_ms;

            let handle = tokio::spawn(async move {
                let _permit = semaphore.acquire().await.unwrap();
                if timeout(Duration::from_millis(timeout_ms), TcpStream::connect(addr))
                    .await
                    .is_ok()
                {
                    let _ = tx
                        .send(format!("{} OPEN {}", addr, detect_service(addr.port())))
                        .await;
                }
            });

            scan_handles.push(handle);
        }
    }

    // Wait for all port scan tasks
    for handle in scan_handles {
        handle.await.unwrap();
    }
}
