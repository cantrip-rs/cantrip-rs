use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Discard a card if you don't control an Ogre" (CR 608.2c, 701.9a): the "if" ends the sentence, so it is no intervening "if" (CR 603.4).
/// The ability triggers every upkeep, and looks for an Ogre only as it resolves.
fn discard_without_an_ogre(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ogre = g.words(item.object).subtype(Subtype::Ogre);
    if g.permanents_of(item.controller).into_iter().any(|id| g.chars(id).has_subtype(ogre)) {
        return Ok(());
    }
    effects::discard_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        discard_without_an_ogre,
        "At the beginning of your upkeep, discard a card if you don't control an Ogre.",
    )],
    ..oracle::GUTWRENCHER_ONI
};
