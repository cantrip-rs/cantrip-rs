//! The opponents' half of a tempting offer ("Tempting offer — ... Each opponent may ..."): each opponent in turn order starting
//! on the controller's left, each knowing the decisions before them (ruling 2013-10-17), says yes or no to the offer. The card
//! does what the offer gives to the accepting opponents itself, and whatever the controller does for each of them.
//! Tempt with Discovery, Immortality, Reflections, Vengeance, Bunnies and Glory print it;
//! Tempt with Mayhem, whose copies are made one opponent at a time, does not use it (its ruling).

use cantrip_api::*;
use crate::players;

/// Each opponent of `controller`, in turn order from the controller's left (CR 101.4), is asked by `ask` whether they accept
/// the offer; returns the opponents who accepted, in that order. Each opponent is asked only while still in the game
/// (CR 800.4a), as `players::each_in_turn` asks them, so the decisions are told to the others as they are made.
pub fn accepting_opponents(
    g: &mut dyn Game,
    controller: PlayerId,
    mut ask: impl FnMut(&mut dyn Game, PlayerId) -> Result<bool, Suspend>,
) -> Result<Vec<PlayerId>, Suspend> {
    let opponents: Vec<PlayerId> = g.state().turn_order_from(controller).filter(|&p| g.state().opponents(controller).any(|o| o == p)).collect();
    let mut accepted: Vec<PlayerId> = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        if ask(g, opponent)? {
            accepted.push(opponent);
        }
        Ok(())
    })?;
    Ok(accepted)
}
