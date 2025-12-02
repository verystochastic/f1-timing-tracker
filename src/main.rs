use anyhow::Result;
use chrono::Utc;
use colored::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::time::{sleep, Duration};

const BASE_URL: &str = "https://api.openf1.org/v1";

#[derive(Debug, Deserialize, Serialize, Clone)]
struct Session {
    session_key: i32,
    meeting_key: i32,
    session_name: String,
    session_type: String,
    location: String,
    date_start: String,
    date_end: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct Position {
    date: String,
    session_key: i32,
    position: i32,
    driver_number: i32,
    meeting_key: i32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct Driver {
    driver_number: i32,
    full_name: Option<String>,
    name_acronym: Option<String>,
    team_name: Option<String>,
    team_colour: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct Lap {
    date_start: Option<String>,
    driver_number: i32,
    duration_sector_1: Option<f64>,
    duration_sector_2: Option<f64>,
    duration_sector_3: Option<f64>,
    i1_speed: Option<i32>,
    i2_speed: Option<i32>,
    is_pit_out_lap: Option<bool>,
    lap_duration: Option<f64>,
    lap_number: i32,
    meeting_key: Option<i32>,
    session_key: i32,
    st_speed: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct Stint {
    compound: Option<String>,
    driver_number: i32,
    lap_end: Option<i32>,
    lap_start: i32,
    meeting_key: Option<i32>,
    session_key: i32,
    stint_number: i32,
    tyre_age_at_start: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct Pit {
    date: String,
    driver_number: i32,
    lap_number: i32,
    meeting_key: Option<i32>,
    pit_duration: Option<f64>,
    session_key: i32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct RaceControl {
    category: Option<String>,
    date: String,
    driver_number: Option<i32>,
    flag: Option<String>,
    lap_number: Option<i32>,
    meeting_key: Option<i32>,
    message: String,
    scope: Option<String>,
    sector: Option<i32>,
    session_key: i32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct Interval {
    date: String,
    driver_number: i32,
    gap_to_leader: Option<String>,
    interval: Option<String>,
    meeting_key: Option<i32>,
    session_key: i32,
}

struct F1Client {
    client: reqwest::Client,
}

impl F1Client {
    fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }

    async fn get_latest_session(&self) -> Result<Option<Session>> {
        // Try to get sessions from the past week
        let now = Utc::now();
        let week_ago = now - chrono::Duration::days(7);
        let date_filter = week_ago.format("%Y-%m-%d").to_string();

        let url = format!("{}/sessions?date_start>={}", BASE_URL, date_filter);
        let mut sessions: Vec<Session> = self.client.get(&url).send().await?.json().await?;

        // Sort by date_start to get the most recent
        sessions.sort_by(|a, b| b.date_start.cmp(&a.date_start));

        Ok(sessions.into_iter().next())
    }

    async fn get_positions(&self, session_key: i32) -> Result<Vec<Position>> {
        let url = format!("{}/position?session_key={}", BASE_URL, session_key);
        let positions: Vec<Position> = self.client.get(&url).send().await?.json().await?;
        Ok(positions)
    }

    async fn get_drivers(&self) -> Result<Vec<Driver>> {
        let url = format!("{}/drivers", BASE_URL);
        let drivers: Vec<Driver> = self.client.get(&url).send().await?.json().await?;
        Ok(drivers)
    }

    async fn get_laps(&self, session_key: i32) -> Result<Vec<Lap>> {
        let url = format!("{}/laps?session_key={}", BASE_URL, session_key);
        let laps: Vec<Lap> = self.client.get(&url).send().await?.json().await?;
        Ok(laps)
    }

    async fn get_stints(&self, session_key: i32) -> Result<Vec<Stint>> {
        let url = format!("{}/stints?session_key={}", BASE_URL, session_key);
        let stints: Vec<Stint> = self.client.get(&url).send().await?.json().await?;
        Ok(stints)
    }

    async fn get_pit_stops(&self, session_key: i32) -> Result<Vec<Pit>> {
        let url = format!("{}/pit?session_key={}", BASE_URL, session_key);
        let pits: Vec<Pit> = self.client.get(&url).send().await?.json().await?;
        Ok(pits)
    }

    async fn get_race_control(&self, session_key: i32) -> Result<Vec<RaceControl>> {
        let url = format!("{}/race_control?session_key={}", BASE_URL, session_key);
        let race_control: Vec<RaceControl> = self.client.get(&url).send().await?.json().await?;
        Ok(race_control)
    }

    async fn get_intervals(&self, session_key: i32) -> Result<Vec<Interval>> {
        let url = format!("{}/intervals?session_key={}", BASE_URL, session_key);
        let intervals: Vec<Interval> = self.client.get(&url).send().await?.json().await?;
        Ok(intervals)
    }
}

fn get_latest_positions(positions: Vec<Position>) -> HashMap<i32, Position> {
    let mut latest_positions: HashMap<i32, Position> = HashMap::new();

    for position in positions {
        latest_positions
            .entry(position.driver_number)
            .and_modify(|e| {
                if position.date > e.date {
                    *e = position.clone();
                }
            })
            .or_insert(position);
    }

    latest_positions
}

fn find_fastest_lap_driver(laps: &[Lap]) -> Option<i32> {
    laps.iter()
        .filter_map(|lap| lap.lap_duration.map(|duration| (lap.driver_number, duration)))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(driver_number, _)| driver_number)
}

fn find_fastest_sectors(laps: &[Lap]) -> (Option<i32>, Option<i32>, Option<i32>) {
    let fastest_s1 = laps.iter()
        .filter_map(|lap| lap.duration_sector_1.map(|d| (lap.driver_number, d)))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(dn, _)| dn);

    let fastest_s2 = laps.iter()
        .filter_map(|lap| lap.duration_sector_2.map(|d| (lap.driver_number, d)))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(dn, _)| dn);

    let fastest_s3 = laps.iter()
        .filter_map(|lap| lap.duration_sector_3.map(|d| (lap.driver_number, d)))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(dn, _)| dn);

    (fastest_s1, fastest_s2, fastest_s3)
}

fn get_current_stints(stints: Vec<Stint>) -> HashMap<i32, Stint> {
    let mut current_stints: HashMap<i32, Stint> = HashMap::new();

    for stint in stints {
        current_stints
            .entry(stint.driver_number)
            .and_modify(|e| {
                if stint.stint_number > e.stint_number {
                    *e = stint.clone();
                }
            })
            .or_insert(stint);
    }

    current_stints
}

fn count_pit_stops(pits: Vec<Pit>) -> HashMap<i32, usize> {
    let mut pit_counts: HashMap<i32, usize> = HashMap::new();

    for pit in pits {
        *pit_counts.entry(pit.driver_number).or_insert(0) += 1;
    }

    pit_counts
}

fn get_latest_laps(laps: Vec<Lap>) -> HashMap<i32, Lap> {
    let mut latest_laps: HashMap<i32, Lap> = HashMap::new();

    for lap in laps {
        latest_laps
            .entry(lap.driver_number)
            .and_modify(|e| {
                if lap.lap_number > e.lap_number {
                    *e = lap.clone();
                }
            })
            .or_insert(lap);
    }

    latest_laps
}

fn get_track_status(race_control: Vec<RaceControl>) -> Option<String> {
    // Get the most recent track-wide status
    race_control.iter()
        .filter(|rc| rc.scope.as_deref() == Some("Track"))
        .max_by(|a, b| a.date.cmp(&b.date))
        .and_then(|rc| {
            if let Some(flag) = &rc.flag {
                Some(flag.clone())
            } else {
                Some(rc.message.clone())
            }
        })
}

fn get_latest_intervals(intervals: Vec<Interval>) -> HashMap<i32, Interval> {
    let mut latest_intervals: HashMap<i32, Interval> = HashMap::new();

    for interval in intervals {
        latest_intervals
            .entry(interval.driver_number)
            .and_modify(|e| {
                if interval.date > e.date {
                    *e = interval.clone();
                }
            })
            .or_insert(interval);
    }

    latest_intervals
}

fn format_lap_time(seconds: f64) -> String {
    let minutes = (seconds / 60.0).floor() as i32;
    let remaining_seconds = seconds - (minutes as f64 * 60.0);
    format!("{}:{:06.3}", minutes, remaining_seconds)
}

fn display_standings(
    positions: &HashMap<i32, Position>,
    drivers_map: &HashMap<i32, Driver>,
    fastest_lap_driver: Option<i32>,
    fastest_sectors: (Option<i32>, Option<i32>, Option<i32>),
    current_stints: &HashMap<i32, Stint>,
    pit_counts: &HashMap<i32, usize>,
    latest_laps: &HashMap<i32, Lap>,
    track_status: Option<String>,
    intervals: &HashMap<i32, Interval>,
    session: &Session,
) {
    let mut standings: Vec<_> = positions.values().collect();
    standings.sort_by_key(|p| p.position);

    let (fastest_s1, fastest_s2, fastest_s3) = fastest_sectors;

    // Calculate current lap (maximum lap number from all drivers)
    let current_lap = latest_laps.values()
        .map(|lap| lap.lap_number)
        .max()
        .unwrap_or(0);

    // Calculate elapsed time
    let now = Utc::now();
    let session_start = chrono::DateTime::parse_from_rfc3339(&session.date_start)
        .ok()
        .map(|dt| dt.with_timezone(&Utc));

    let elapsed_display = if let Some(start) = session_start {
        let elapsed = now.signed_duration_since(start);
        if elapsed.num_seconds() > 0 {
            let hours = elapsed.num_hours();
            let minutes = (elapsed.num_minutes() % 60).abs();
            let seconds = (elapsed.num_seconds() % 60).abs();
            if hours > 0 {
                format!("{}:{:02}:{:02}", hours, minutes, seconds)
            } else {
                format!("{}:{:02}", minutes, seconds)
            }
        } else {
            "Not started".to_string()
        }
    } else {
        "Unknown".to_string()
    };

    println!("\n{:=<145}", "");
    println!("  F1 LIVE STANDINGS - {} ({})", session.session_name, session.location);
    println!("  Lap: {} | Elapsed: {} | Updated: {}",
        if current_lap > 0 { current_lap.to_string() } else { "N/A".to_string() },
        elapsed_display,
        now.format("%H:%M:%S UTC"));
    if let Some(status) = track_status {
        let status_colored = match status.as_str() {
            s if s.contains("GREEN") => status.green(),
            s if s.contains("YELLOW") => status.yellow(),
            s if s.contains("RED") => status.red(),
            _ => status.white(),
        };
        println!("  Track Status: {}", status_colored);
    }
    println!("{:=<145}", "");
    println!(
        "{:<4} {:<18} {:<10} {:<11} {:<8} {:<6} {:<5} {:<4} {:<3} {:<3} {:<3}",
        "POS", "DRIVER", "GAP", "LAST LAP", "TIRE", "LAPS", "PITS", "FL", "S1", "S2", "S3"
    );
    println!("{:-<145}", "");

    for pos_data in standings {
        let driver = drivers_map.get(&pos_data.driver_number);
        let driver_name = driver
            .and_then(|d| d.name_acronym.as_deref())
            .unwrap_or("UNK");

        // Gap to leader from intervals data
        let gap = intervals
            .get(&pos_data.driver_number)
            .and_then(|i| i.gap_to_leader.clone())
            .unwrap_or_else(|| {
                if pos_data.position == 1 {
                    "LEADER".to_string()
                } else {
                    "--".to_string()
                }
            });

        // Last lap time
        let last_lap_time = latest_laps
            .get(&pos_data.driver_number)
            .and_then(|lap| lap.lap_duration)
            .map(|d| format_lap_time(d))
            .unwrap_or_else(|| "--".to_string());

        // Tire compound
        let tire = current_stints
            .get(&pos_data.driver_number)
            .and_then(|s| s.compound.as_deref())
            .map(|c| match c {
                "SOFT" => "S".to_string(),
                "MEDIUM" => "M".to_string(),
                "HARD" => "H".to_string(),
                "INTERMEDIATE" => "I".to_string(),
                "WET" => "W".to_string(),
                _ => c.chars().next().unwrap_or('?').to_string(),
            })
            .unwrap_or_else(|| "-".to_string());

        // Stint laps
        let stint_laps = if let Some(stint) = current_stints.get(&pos_data.driver_number) {
            if let Some(lap) = latest_laps.get(&pos_data.driver_number) {
                let laps_on_tire = lap.lap_number - stint.lap_start + 1;
                format!("{}", laps_on_tire)
            } else {
                "-".to_string()
            }
        } else {
            "-".to_string()
        };

        // Pit stops
        let pits = pit_counts.get(&pos_data.driver_number).copied().unwrap_or(0);

        // Sector indicators
        let s1_ind = if fastest_s1 == Some(pos_data.driver_number) { "✓".purple() } else { " ".normal() };
        let s2_ind = if fastest_s2 == Some(pos_data.driver_number) { "✓".purple() } else { " ".normal() };
        let s3_ind = if fastest_s3 == Some(pos_data.driver_number) { "✓".purple() } else { " ".normal() };

        let is_fastest_lap = fastest_lap_driver.map_or(false, |fl| fl == pos_data.driver_number);

        if is_fastest_lap {
            println!(
                "{:<4} {:<18} {:<10} {:<11} {:<8} {:<6} {:<5} {:<4} {:<3} {:<3} {:<3}",
                pos_data.position.to_string().bright_magenta(),
                driver_name.bright_magenta(),
                gap.bright_magenta(),
                last_lap_time.bright_magenta(),
                tire.bright_magenta(),
                stint_laps.bright_magenta(),
                pits.to_string().bright_magenta(),
                "✓".bright_magenta(),
                s1_ind,
                s2_ind,
                s3_ind
            );
        } else {
            println!(
                "{:<4} {:<18} {:<10} {:<11} {:<8} {:<6} {:<5} {:<4} {:<3} {:<3} {:<3}",
                pos_data.position,
                driver_name,
                gap,
                last_lap_time,
                tire,
                stint_laps,
                pits,
                " ",
                s1_ind,
                s2_ind,
                s3_ind
            );
        }
    }
    println!("{:=<145}\n", "");
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("F1 Live Tracker - Initializing...\n");

    let client = F1Client::new();

    println!("Fetching latest session...");
    let session = match client.get_latest_session().await? {
        Some(s) => {
            println!("Found session: {} - {} at {}", s.session_name, s.session_type, s.location);
            s
        }
        None => {
            println!("No active or upcoming sessions found.");
            return Ok(());
        }
    };

    println!("Fetching driver information...");
    let drivers = client.get_drivers().await?;
    let drivers_map: HashMap<i32, Driver> = drivers
        .into_iter()
        .map(|d| (d.driver_number, d))
        .collect();
    println!("Loaded {} drivers\n", drivers_map.len());

    println!("Starting live updates (every 60 seconds). Press Ctrl+C to stop.\n");

    loop {
        match client.get_positions(session.session_key).await {
            Ok(positions) => {
                if positions.is_empty() {
                    println!("No position data available yet for this session.");
                } else {
                    let latest_positions = get_latest_positions(positions);

                    // Fetch lap data
                    let laps = match client.get_laps(session.session_key).await {
                        Ok(laps) => laps,
                        Err(e) => {
                            eprintln!("Error fetching lap data: {}", e);
                            Vec::new()
                        }
                    };

                    // Fetch stint data
                    let stints = match client.get_stints(session.session_key).await {
                        Ok(stints) => stints,
                        Err(e) => {
                            eprintln!("Error fetching stint data: {}", e);
                            Vec::new()
                        }
                    };

                    // Fetch pit stop data
                    let pit_stops = match client.get_pit_stops(session.session_key).await {
                        Ok(pits) => pits,
                        Err(e) => {
                            eprintln!("Error fetching pit data: {}", e);
                            Vec::new()
                        }
                    };

                    // Fetch race control data
                    let race_control = match client.get_race_control(session.session_key).await {
                        Ok(rc) => rc,
                        Err(e) => {
                            eprintln!("Error fetching race control data: {}", e);
                            Vec::new()
                        }
                    };

                    // Fetch interval data
                    let intervals = match client.get_intervals(session.session_key).await {
                        Ok(intervals) => intervals,
                        Err(e) => {
                            eprintln!("Error fetching interval data: {}", e);
                            Vec::new()
                        }
                    };

                    // Process data
                    let fastest_lap_driver = find_fastest_lap_driver(&laps);
                    let fastest_sectors = find_fastest_sectors(&laps);
                    let current_stints = get_current_stints(stints);
                    let pit_counts = count_pit_stops(pit_stops);
                    let latest_laps = get_latest_laps(laps);
                    let track_status = get_track_status(race_control);
                    let latest_intervals = get_latest_intervals(intervals);

                    display_standings(
                        &latest_positions,
                        &drivers_map,
                        fastest_lap_driver,
                        fastest_sectors,
                        &current_stints,
                        &pit_counts,
                        &latest_laps,
                        track_status,
                        &latest_intervals,
                        &session,
                    );
                }
            }
            Err(e) => {
                eprintln!("Error fetching positions: {}", e);
            }
        }

        sleep(Duration::from_secs(60)).await;
    }
}
