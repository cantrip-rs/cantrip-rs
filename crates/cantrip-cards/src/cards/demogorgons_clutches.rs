use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards two cards, mills two cards, and loses 2 life." (CR 701.9a, 701.17a, 119.3): the target discards
/// first, by its own choice, then mills two and loses two life, all in one sentence. Nothing happens if the target is no longer
/// legal as the spell resolves (CR 608.2b).
fn target_opponent_discards_mills_and_loses_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    effects::target_player_discards::<2>(g, item)?;
    g.mill(player, 2);
    g.lose_life(player, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], target_opponent_discards_mills_and_loses_two),
    ..oracle::DEMOGORGONS_CLUTCHES
};
