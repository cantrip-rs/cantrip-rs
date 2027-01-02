use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "Commander creatures you own have "{1}, Sacrifice another creature or an artifact: This creature deals 1 damage to any target.""
/// (CR 113.6, 613.1f, 903.3): each commander creature you own has the ability, its controller activating it. Sacrificing an
/// artifact commander creature itself is allowed (the 2022-06-10 ruling). "Choose a Background" is a deck-building rule.
pub static CARD: CardDef = CardDef {
    delayed: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::another_creature_or_an_artifact)),
        effects::damage_first_target::<1>,
        "{1}, Sacrifice another creature or an artifact: This creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"{1}, Sacrifice another creature or an artifact: This creature deals 1 damage to any target.\"",
    )],
    ..oracle::STREET_URCHIN
};
