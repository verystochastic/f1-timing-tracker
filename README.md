# F1 Live Tracker

A Rust CLI application for tracking Formula 1 races in real-time using the OpenF1 API.

## Features

- 🏎️ Real-time race position updates every 60 seconds
- 📊 Clean, formatted standings display
- 🆓 Uses the free OpenF1 API (no API key required)
- ⚡ Built with async Rust for efficient performance

## Prerequisites

- Rust 1.70 or higher
- Internet connection

## Installation

1. Clone or navigate to the project directory:
```bash
cd f1-live-tracker
```

2. Build the project:
```bash
cargo build --release
```

## Usage

Run the application:
```bash
cargo run --release
```

The application will:
1. Fetch the latest/current F1 session
2. Load driver information
3. Display live standings every 60 seconds
4. Continue until you press Ctrl+C

## Example Output

```
================================================================================
  F1 LIVE STANDINGS
================================================================================
POS   DRIVER               TEAM                      TIME
--------------------------------------------------------------------------------
1     Max VERSTAPPEN       Red Bull Racing           14:32:15
2     Charles LECLERC      Ferrari                   14:32:16
3     Lewis HAMILTON       Mercedes                  14:32:17
...
================================================================================
```

## API Information

This application uses the [OpenF1 API](https://openf1.org/), which provides:
- Real-time and historical Formula 1 data
- Free access with no API key required
- Data updated throughout race sessions

## License

MIT
