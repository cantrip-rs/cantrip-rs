//! "Have an opponent gain N life" as a cost (CR 118.3, 119.7).

use cantrip_api::*;

/// The payer's opponents who can gain life: a player who can't can't be chosen for it, and with none the cost can't be paid
/// (CR 119.7, 118.3).
fn can_gain(q: &dyn Query, payer: PlayerId) -> Vec<PlayerId> {
    q.state().opponents(payer).filter(|&p| q.can_gain_life(p)).collect()
}

/// "An opponent gains `LIFE` life" as a cost (CR 118.3), as many times as its number: the payer chooses the opponent, among those
/// who can gain life, where more than one could. A gain that something replaces with nothing still paid it (CR 118.11).
/// Invigorate (3) and Roar of Jukai (5) print it.
pub const fn an_opponent_gains_life<const LIFE: i32>() -> pay::PayRule {
    pay::PayRule {
        does: pay::Does::NOTHING.adding(),
        able: |q, p| !can_gain(q, p.asker.controller).is_empty(),
        pay: |g, p, _| {
            let payer = p.asker.controller;
            for _ in 0..p.n {
                let candidates = can_gain(g, payer);
                let opponent = match candidates.as_slice() {
                    [only] => Some(*only),
                    _ => crate::choose::player(g, payer, p.asker.source, candidates, "GainLife", LIFE as u32)?,
                };
                let Some(opponent) = opponent else { return Ok(None) };
                g.gain_life(opponent, LIFE);
            }
            Ok(Some(Vec::new()))
        },
        words: |_, _| format!("An opponent gains {LIFE} life"),
        ..pay::PayRule::NOTHING
    }
}
