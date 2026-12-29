use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Draw a card. If a graveyard has twenty or more cards in it, draw three cards instead." (CR 121.1, 614.1a): judged as the
/// spell begins to resolve (the ruling), while it is still on the stack; any one player's graveyard.
fn visions(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let twenty = g.state().seats().any(|p| g.state().graveyard_cards(p).count() >= 20);
    g.draw(item.controller, if twenty { 3 } else { 1 });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], visions), ..oracle::VISIONS_OF_BEYOND };
