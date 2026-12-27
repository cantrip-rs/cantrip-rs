use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{4}: Scry 1, then reveal the top card of your library. If it's a land card, put it onto the battlefield tapped. Otherwise, draw a
/// card." (CR 701.22, 701.20a). The revealed card is the one on top after the scry, and the draw takes that same card, so it happens
/// only when that card is not a land.
fn scry_then_reveal_put_land_tapped_or_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(top) = effects::scry_then_reveal_top::<1>(g, item)? else { return Ok(()) };
    if g.chars(top).is(CardType::Land) {
        g.put_onto_battlefield(top, item.controller, true)?;
    } else {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}"),
        scry_then_reveal_put_land_tapped_or_draw,
        "{4}: Scry 1, then reveal the top card of your library. If it's a land card, put it onto the battlefield tapped. Otherwise, draw a card.",
    )],
    ..oracle::THRASIOS_TRITON_HERO
};
