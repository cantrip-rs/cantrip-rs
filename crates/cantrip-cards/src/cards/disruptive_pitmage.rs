use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1}" (CR 118.12): the counter applies only when the spell's controller
/// does not pay. The {T} cost makes it usable once per untap. Morph {U} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{U}")), "Morph {U}")],
    abilities: &[ability(
        TAP,
        effects::counter_first_target_unless_pays::<1>,
        "{T}: Counter target spell unless its controller pays {1}.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::DISRUPTIVE_PITMAGE
};
