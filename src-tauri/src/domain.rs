//! Pure duration projection helpers. Keep these independent of Tauri and SQLite.
use chrono::{DateTime, Utc};

pub fn overlap_ms(a_start: i64, a_end: i64, b_start: i64, b_end: i64) -> i64 {
    (a_end.min(b_end) - a_start.max(b_start)).max(0)
}

pub fn credited_ms(start: i64, end: i64, exclusions: &[(i64, i64)]) -> i64 {
    let mut clipped: Vec<(i64, i64)> = exclusions.iter().filter_map(|&(a,b)| {
        let x=a.max(start); let y=b.min(end); (y>x).then_some((x,y))
    }).collect();
    clipped.sort_unstable();
    let mut removed=0; let mut tail=start;
    for (a,b) in clipped { removed += (b-tail.max(a)).max(0); tail=tail.max(b); }
    (end-start-removed).max(0)
}

pub fn utc_ms(t: DateTime<Utc>) -> i64 { t.timestamp_millis() }

#[cfg(test)] mod tests {
 use super::*;
 #[test] fn disjoint_intervals_have_no_overlap() { assert_eq!(overlap_ms(0,10,20,30),0); }
 #[test] fn overlapping_idle_is_subtracted_once() { assert_eq!(credited_ms(0,3_600_000,&[(0,1_200_000),(600_000,1_800_000)]),1_800_000); }
 #[test] fn excluded_idle_is_clipped_to_session() { assert_eq!(credited_ms(100,200,&[(0,150),(180,300)]),30); }
 #[test] fn empty_exclusions_preserve_time() { assert_eq!(credited_ms(0,60000,&[]),60000); }
}
