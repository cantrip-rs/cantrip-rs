use cantrip_api::*;
use cantrip_mechanics::{effects, populate, targets};
use cantrip_oracle as oracle;

/// "Exile target creature, then populate" (CR 701.36a): the populate comes after the exile on the same resolution.
fn exile_it_then_populate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target(g, item)?;
    populate::populate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_it_then_populate),
    ..oracle::TROSTANIS_JUDGMENT
};
