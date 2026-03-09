# NetScanner

NetScanner is a lightweight asynchronous network scanner written in Rust.
It performs host discovery and concurrent TCP port scanning across a network range.

The project demonstrates modern Rust networking techniques using Tokio for asynchronous execution.

---

## Features

* CIDR-based network scanning
* Host discovery using TCP probes
* Concurrent port scanning
* Configurable concurrency limits
* Service detection for common ports
* Asynchronous task execution with Tokio
* CLI argument parsing with Clap

---

## How It Works

NetScanner uses a **two-phase scanning process**:

### 1. Host Discovery

Each IP address in the target network is probed on common ports (80 and 443) to determine if the host is reachable.

### 2. Port Scanning

Ports are scanned only on hosts that respond during discovery, greatly reducing scan time.

---

## Installation

Clone the repository:

```
git clone https://github.com/Byte-Cell/netscanner.git
cd netscanner
```

Build the project:

```
cargo build --release
```

Run the scanner:

```
cargo run -- <network> [options]
```

---

## Usage

```
cargo run -- <network> -p <ports> --concurrency <number>
```

### Example

Scan common web ports on your local network:

```
cargo run -- 10.0.0.0/24 -p 80,443
```

Scan multiple ports:

```
cargo run -- 10.0.0.0/24 -p 22,80,443,8080
```

Scan a port range:

```
cargo run -- 10.0.0.0/24 -p 1-1000
```

Limit concurrency:

```
cargo run -- 10.0.0.0/24 -p 22,80 --concurrency 50
```

---

## CLI Options

| Option        | Description                     | Default  |
| ------------- | ------------------------------- | -------- |
| network       | Target network in CIDR notation | required |
| -p, --ports   | Ports to scan (comma or range)  | 80       |
| --concurrency | Maximum concurrent scans        | 100      |

---

## Example Output

```
Host alive: 10.0.0.1
Host alive: 10.0.0.158

10.0.0.1:80 OPEN HTTP
10.0.0.1:443 OPEN HTTPS
10.0.0.158:22 OPEN SSH
```

---

## Technologies Used

* Rust
* Tokio (async runtime)
* Clap (CLI argument parsing)
* ipnetwork (CIDR parsing)

---

## Project Structure

```
src/
 └── main.rs
```

Main components include:

* CLI argument parsing
* Host discovery
* Concurrent port scanning
* Service detection
* Asynchronous task management

---

## Educational Purpose

This project was built to explore:

* asynchronous Rust programming
* network scanning techniques
* concurrency control using semaphores
* message passing using channels

---

## Legal Notice

This tool is intended for **educational purposes and authorized network testing only**.

Do not scan networks without permission.

---

## Future Improvements

Potential enhancements include:

* UDP scanning
* banner grabbing
* OS fingerprinting
* JSON output
* progress indicators
* IPv6 scanning


