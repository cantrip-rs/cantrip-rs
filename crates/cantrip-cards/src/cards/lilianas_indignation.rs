use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Mill X cards. Target player loses 2 life for each creature card put into your graveyard this way." (CR 701.17a):
/// a milled card that a replacement effect put somewhere else (CR 701.17c) does not count.
fn mill_x_then_lose_two_for_each_creature_milled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let milled = g.mill(item.controller, item.x);
    g.end_sentence();
    let creatures = milled.iter().filter(|&&card| g.obj(card).zone.kind() == ZoneKind::Graveyard && g.chars(card).is(CardType::Creature)).count() as i32;
    g.lose_life(player, 2 * creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], mill_x_then_lose_two_for_each_creature_milled),
    ..oracle::LILIANAS_INDIGNATION
};
