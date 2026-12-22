use cantrip_api::*;
use cantrip_mechanics::{effects, foretell};
use cantrip_oracle as oracle;

/// "Scry 2, then draw two cards." The scry is done in full before the draw (CR 701.22a, 608.2c). Foretell {1}{U} (CR 702.143a).
fn behold_the_multiverse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry_two(g, item)?;
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], behold_the_multiverse),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{U}")),
    ..oracle::BEHOLD_THE_MULTIVERSE
};
