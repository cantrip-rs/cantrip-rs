use cantrip_api::*;
use cantrip_mechanics::{flashback, targets, zone_cast_from};
use cantrip_oracle as oracle;

/// "Target player mills X cards. If this spell was cast from a graveyard, that player mills twice that many cards instead."
/// (CR 701.17a, 107.3a.) One mill of X or of twice X, X the value announced for the cost paid, the flashback cost's too.
fn increasing_confusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let times = if zone_cast_from(g, item.object) == Some(ZoneKind::Graveyard) { 2 } else { 1 };
    g.mill(player, u32::from(item.x) * times);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], increasing_confusion),
    ways: &[flashback::way(cost("{X}{U}"), "Flashback {X}{U}")],
    ..oracle::INCREASING_CONFUSION
};
