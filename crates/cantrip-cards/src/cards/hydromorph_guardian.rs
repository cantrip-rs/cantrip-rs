use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{U}, Sacrifice this creature: Counter target spell that targets a creature you control." (CR 602.2, 701.21a, 115.1): the
/// Guardian is sacrificed as the cost is paid, so it is gone before the spell is countered. A spell that targets the Guardian
/// itself then targets no creature the controller controls any more, and the ability is countered for want of a legal target
/// (CR 608.2b, 400.7); the spell must target another creature the Guardian's controller controls.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(SACRIFICE_THIS),
        effects::counter_first_target,
        "{U}, Sacrifice this creature: Counter target spell that targets a creature you control.",
    )
    .targets(&[targets::SPELL_THAT_TARGETS_A_CREATURE_YOU_CONTROL])],
    ..oracle::HYDROMORPH_GUARDIAN
};
