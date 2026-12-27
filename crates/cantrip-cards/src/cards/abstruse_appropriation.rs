use cantrip_api::*;
use cantrip_mechanics::{devoid, targets};
use cantrip_oracle as oracle;

/// "Exile target nonland permanent. You may cast that card for as long as it remains exiled, and you may spend colorless mana as
/// though it were mana of any color to cast that spell." (CR 611.2a, 609.4b): the grant is about the card in exile, so a token, or a
/// permanent that ended up elsewhere, gives nothing to cast.
fn exile_it_and_you_may_cast_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let card = g.exile(permanent);
    if g.obj(card).zone.is(ZoneKind::Exile) {
        g.allow_play(card, item.controller, PlayGrant { colorless_as_any_color: true, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::NONLAND_PERMANENT], exile_it_and_you_may_cast_that_card),
    ..oracle::ABSTRUSE_APPROPRIATION
};
