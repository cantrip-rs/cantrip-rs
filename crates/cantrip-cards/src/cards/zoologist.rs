use cantrip_api::*;
use cantrip_mechanics::top_of_library;
use cantrip_oracle as oracle;

/// "Reveal the top card of your library. If it's a creature card, put it onto the battlefield. Otherwise, put it into your
/// graveyard." (CR 701.20a, 608.2c): "otherwise" is about a card that is no creature card, so a creature card that can't enter
/// (Grafdigger's Cage) stays on top of the library. An empty library reveals nothing.
fn reveal_top_creature_onto_battlefield_else_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.reveal(you, &[top]);
    if g.chars(top).is(CardType::Creature) {
        g.put_onto_battlefield(top, you, false)?;
    } else {
        g.put_into_graveyard(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G}").and(TAP),
        reveal_top_creature_onto_battlefield_else_graveyard,
        "{3}{G}, {T}: Reveal the top card of your library. If it's a creature card, put it onto the battlefield. Otherwise, put it into your graveyard.",
    )],
    ..oracle::ZOOLOGIST
};
