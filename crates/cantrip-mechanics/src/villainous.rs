//! Facing a villainous choice (CR 701.55): "[a player] faces a villainous choice - [option A], or [option B]" means that player
//! chooses one of the two, and then everything the chosen option says is done. Davros, Dalek Creator and Sycorax Commander say it.

use crate::{choose, players};
use cantrip_api::*;

/// "[Each of `facing`] faces a villainous choice" (CR 701.55a), in the order given, which is APNAP order (CR 701.55d): each player
/// still in the game as their turn comes chooses one of the two `options`, `carry_out` does what the one chosen says (0 the first, 1
/// the second), and only then does the next player choose. Either option may be chosen, one that is impossible too, and as much of it
/// as can be is done (CR 701.55b). A player who leaves the game instead of choosing chose nothing (CR 800.4a).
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
        let chosen = choose::one_of(g, player, item.object, options.to_vec())?;
        if !players::reached(g, player) {
            continue;
        }
        carry_out(g, player, chosen)?;
        g.end_sentence();
    }
    Ok(())
}
