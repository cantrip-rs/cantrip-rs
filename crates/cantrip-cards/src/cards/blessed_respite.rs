use cantrip_api::*;
use cantrip_mechanics::{library, prevention, targets};
use cantrip_oracle as oracle;

/// "Target player shuffles their graveyard into their library. Prevent all combat damage that would be dealt this turn."
/// (CR 701.24c, 615.1): the shuffle happens with an empty graveyard too, and the spell itself is not yet in its
/// graveyard (the rulings, 2021-06-18).
fn respite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    library::shuffle_graveyard_into_library(g, player);
    g.end_sentence();
    prevention::all_combat_damage_this_turn(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], respite),
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::BLESSED_RESPITE
};
