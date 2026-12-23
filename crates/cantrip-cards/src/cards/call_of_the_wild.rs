use cantrip_api::*;
use cantrip_mechanics::top_of_library;
use cantrip_oracle as oracle;

/// Reveal the top card of your library. If it's a creature card, put it onto the battlefield under your control. Otherwise,
/// put it into your graveyard.
fn reveal_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&top) = top_of_library(g, item.controller, 1).first() else { return Ok(()) };
    g.reveal(item.controller, &[top]);
    if g.chars(top).is(CardType::Creature) {
        g.put_onto_battlefield_by(top, item.controller, false, item.controller)?;
    } else {
        g.put_into_graveyard(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{G}{G}"), reveal_the_top_card, "{2}{G}{G}: Reveal the top card of your library. If it's a creature card, put it onto the battlefield. Otherwise, put it into your graveyard.")],
    ..oracle::CALL_OF_THE_WILD
};
