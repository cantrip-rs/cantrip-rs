use cantrip_api::*;
use cantrip_mechanics::{manifest, top_of_library};
use cantrip_oracle as oracle;

/// "Manifest the top two cards of your library" (CR 701.40a): the cards that were on top as the spell began to resolve, one at a time
/// (CR 701.40e), or the one a library of one card has.
fn manifest_the_top_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let top = top_of_library(g, item.controller, 2);
    manifest::manifest_cards(g, item.controller, &top)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], manifest_the_top_two), ..oracle::ETHEREAL_AMBUSH };
