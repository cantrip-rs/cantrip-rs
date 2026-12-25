use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever an opponent searches their library, you gain 1 life and draw a card." The search counts whether or not it finds
/// anything (CR 701.23); the controller gains and draws.
fn gain_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_SEARCHES_THEIR_LIBRARY,
        gain_and_draw,
        "Whenever an opponent searches their library, you gain 1 life and draw a card.",
    )],
    ..oracle::ARCHIVIST_OF_OGHMA
};
