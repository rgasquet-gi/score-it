// SPDX-License-Identifier: Apache-2.0
//! ELO ratings for multiplayer games.
//!
//! A game with N players is treated as every pair of players meeting once:
//! the better-ranked player of a pair wins that duel, equal ranks draw. Each
//! duel uses the classic ELO update, scaled by 1/(N-1) so that a big table
//! does not move ratings more than a duel would.

/// Rating given to a new player.
pub const INITIAL_RATING: i32 = 1200;

/// How fast ratings move.
pub const K_FACTOR: f64 = 32.0;

/// Probability that a player rated `a` beats a player rated `b`.
pub fn expected(a: f64, b: f64) -> f64 {
    1.0 / (1.0 + 10f64.powf((b - a) / 400.0))
}

/// Rating changes for each player, given current ratings and final ranks
/// (1 = best). Both slices must have the same length.
pub fn deltas(ratings: &[i32], ranks: &[u32]) -> Vec<i32> {
    assert_eq!(ratings.len(), ranks.len(), "one rank per rating");
    let n = ratings.len();
    if n < 2 {
        return vec![0; n];
    }
    let scale = K_FACTOR / (n as f64 - 1.0);
    (0..n)
        .map(|i| {
            let d: f64 = (0..n)
                .filter(|&j| j != i)
                .map(|j| {
                    let actual = match ranks[i].cmp(&ranks[j]) {
                        std::cmp::Ordering::Less => 1.0,
                        std::cmp::Ordering::Equal => 0.5,
                        std::cmp::Ordering::Greater => 0.0,
                    };
                    scale * (actual - expected(f64::from(ratings[i]), f64::from(ratings[j])))
                })
                .sum();
            d.round() as i32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duel_between_equals_is_symmetric() {
        assert_eq!(deltas(&[1200, 1200], &[1, 2]), vec![16, -16]);
    }

    #[test]
    fn draw_between_equals_changes_nothing() {
        assert_eq!(deltas(&[1200, 1200], &[1, 1]), vec![0, 0]);
    }

    #[test]
    fn underdog_gains_more() {
        let even = deltas(&[1200, 1200], &[1, 2])[0];
        let upset = deltas(&[1000, 1400], &[1, 2])[0];
        assert!(upset > even);
    }

    #[test]
    fn table_stays_roughly_zero_sum() {
        let d = deltas(&[1200, 1250, 1180, 1300], &[1, 2, 3, 4]);
        assert!(d.iter().sum::<i32>().abs() <= 2);
        assert!(d[0] > 0 && d[3] < 0);
    }

    #[test]
    fn single_player_does_not_move() {
        assert_eq!(deltas(&[1200], &[1]), vec![0]);
    }
}
