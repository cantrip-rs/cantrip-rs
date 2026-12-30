use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player mills four cards. You draw a card for each creature card put into their graveyard this way." (CR 701.17a)
/// A milled card that a replacement effect put somewhere else (CR 701.17c) was not put into the graveyard and does not count.
fn mill_four_and_draw_for_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let milled = g.mill(player, 4);
    g.end_sentence();
    let creatures = milled.iter().filter(|&&card| g.obj(card).zone.kind() == ZoneKind::Graveyard && g.chars(card).is(CardType::Creature)).count();
    g.draw(item.controller, creatures as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], mill_four_and_draw_for_each_creature),
    ..oracle::COERCED_CONFESSION
};
