use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_on_the_battlefield};
use cantrip_oracle as oracle;

/// "Draw a card for each Bird on the battlefield." (CR 121.2, 109.2, 608.2h): the Birds every player controls as the spell resolves,
/// creatures or not; "Bird" is read through this spell's own words (CR 612.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let bird = g.words(item.object).subtype(Subtype::Bird);
    let birds = permanents_with_subtype_on_the_battlefield(g, bird) as u32;
    effects::draw(g, item, birds)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::AIRBORNE_AID };
