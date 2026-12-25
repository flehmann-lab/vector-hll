fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}

#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }

#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
// rev 5 (2026-12-16): polish formatting (check=109ms, ref=9aa1)
// rev 6 (2026-12-25): fix notes (check=134ms, ref=48dd)
