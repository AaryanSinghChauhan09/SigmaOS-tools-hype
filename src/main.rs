#![forbid(unsafe_code)]

//! hype — Markdown presentation tool (CLI front-end over the deck model).
//!
//! Usage:
//!   hype <deck.md> [--slide N] [--width W] [--height H] [--no-color] [--no-footer]
//!   hype list <deck.md>     list slide titles
//!
//! Renders one slide frame to the terminal via render_slide.

use sigmaos_tools_hype::render::{render_slide, RenderOpts};
use sigmaos_tools_hype::Deck;
use std::process::ExitCode;

fn load(path: &str) -> Result<Deck, String> {
    Deck::load(path).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!(
            "usage: hype <deck.md> [--slide N] [--width W] [--height H] [--no-color] [--no-footer]"
        );
        eprintln!("       hype list <deck.md>");
        return ExitCode::from(2);
    }

    // hype list <file>
    if args[0] == "list" {
        let Some(path) = args.get(1) else {
            eprintln!("usage: hype list <deck.md>");
            return ExitCode::from(2);
        };
        return match load(path) {
            Ok(deck) => {
                for (i, t) in deck.titles().iter().enumerate() {
                    println!("{}. {t}", i + 1);
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("hype: {e}");
                ExitCode::FAILURE
            }
        };
    }

    let path = &args[0];
    let mut opts = RenderOpts::default();
    let mut slide_no: Option<usize> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--slide" => {
                i += 1;
                slide_no = args.get(i).and_then(|s| s.parse().ok());
            }
            "--width" => {
                i += 1;
                if let Some(v) = args.get(i).and_then(|s| s.parse().ok()) {
                    opts.width = v;
                }
            }
            "--height" => {
                i += 1;
                if let Some(v) = args.get(i).and_then(|s| s.parse().ok()) {
                    opts.height = v;
                }
            }
            "--no-color" => opts.color = false,
            "--no-footer" => opts.show_footer = false,
            other => {
                eprintln!("hype: unexpected arg: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let mut deck = match load(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("hype: {e}");
            return ExitCode::FAILURE;
        }
    };
    if deck.is_empty() {
        eprintln!("hype: deck has no slides");
        return ExitCode::FAILURE;
    }
    let idx = slide_no.unwrap_or(1).saturating_sub(1).min(deck.len() - 1);
    if deck.goto(idx).is_err() {
        eprintln!("hype: slide {} out of range (1..={})", idx + 1, deck.len());
        return ExitCode::FAILURE;
    }
    let slide = deck.current_slide().unwrap();
    for line in render_slide(slide, &deck, &opts) {
        println!("{line}");
    }
    ExitCode::SUCCESS
}
