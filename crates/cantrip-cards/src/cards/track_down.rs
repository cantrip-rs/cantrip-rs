use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scry 3, then reveal the top card of your library. If it's a creature or land card, draw a card." The revealed card is the
/// one on top after the scry (CR 701.22); the draw happens only if that card is a creature or a land.
fn scry_three_then_draw_if_creature_or_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(top) = effects::scry_then_reveal_top::<3>(g, item)? else { return Ok(()) };
    if g.chars(top).is(CardType::Creature) || g.chars(top).is(CardType::Land) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], scry_three_then_draw_if_creature_or_land),
    ..oracle::TRACK_DOWN
};
