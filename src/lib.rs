#![forbid(unsafe_code)]
pub const ID_WINDOW_SECS: u64 = 45 * 86400;
pub const CLOSE_WINDOW_SECS: u64 = 180 * 86400;
pub fn audit_1031_exchange(relinquished_c: i128, replacement_c: i128, equity_reinvested_c: i128, net_equity_c: i128, elapsed_id_s: u64, elapsed_close_s: u64) -> Option<(bool, i128)> {
    if relinquished_c <= 0 || replacement_c <= 0 || net_equity_c < 0 || equity_reinvested_c < 0 { return None; }
    let deadlines_ok = elapsed_id_s <= ID_WINDOW_SECS && elapsed_close_s <= CLOSE_WINDOW_SECS;
    let price_gap = (relinquished_c - replacement_c).max(0);
    let equity_gap = (net_equity_c - equity_reinvested_c).max(0);
    let taxable_boot_c = price_gap.max(equity_gap);
    Some((deadlines_ok && taxable_boot_c == 0, taxable_boot_c))
}
#[cfg(test)]
mod tests { use super::*; #[test] fn t() { assert_eq!(audit_1031_exchange(250_000_000, 275_000_000, 100_000_000, 100_000_000, 40*86400, 150*86400), Some((true, 0))); } }
