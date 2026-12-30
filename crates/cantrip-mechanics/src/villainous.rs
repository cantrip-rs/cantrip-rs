//! Facing a villainous choice (CR 701.55): "[a player] faces a villainous choice - [option A], or [option B]" means that player
//! chooses one of the two, and then everything the chosen option says is done. Davros, Dalek Creator and Sycorax Commander say it.

use crate::{choose, players};
use cantrip_api::*;

/// "[Each of `facing`] faces a villainous choice" (CR 701.55a), in the order given, which is APNAP order (CR 701.55d): each player
/// still in the game as their turn comes chooses one of the two `options`, `carry_out` does what the one chosen says (0 the first, 1
/// the second), and only then does the next player choose. Either option may be chosen, one that is impossible too, and as much of it
/// as can be is done (CR 701.55b). A player who leaves the game instead of choosing chose nothing (CR 800.4a).
/// "If an opponent would face a villainous choice, they face that choice an additional time" (`Game::additional_villainous_choices`,
/// The Valeyard) has a player choose and do it all again before the next player does: a choice anew each time.
pub fn each_faces_a_choice(
    g: &mut dyn Game,
    item: &StackItem,
    facing: &[PlayerId],
    options: [Label; 2],
    mut carry_out: impl FnMut(&mut dyn Game, PlayerId, u8) -> Result<(), Suspend>,
) -> Result<(), Suspend> {
    for &player in facing {
        if !players::reached(g, player) {
            continue;
        }
        // As they would face it, before what the first choice makes of the board: the replacement effects apply to the one
        // instruction, and the whole of the process is then gone through that many times, one at a time (CR 701.55c), whatever has left meanwhile.
        for _ in 0..=g.additional_villainous_choices(player) {
            if !players::reached(g, player) {
                break;
            }
            let chosen = choose::one_of(g, player, item.object, options.to_vec())?;
            if !players::reached(g, player) {
                break;
            }
            carry_out(g, player, chosen)?;
            g.end_sentence();
        }
    }
    Ok(())
}
