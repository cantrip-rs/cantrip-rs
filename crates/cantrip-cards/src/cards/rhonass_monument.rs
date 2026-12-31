use cantrip_api::*;
use cantrip_mechanics::triggers::CREATURE_SPELL_YOU_CAST;
use cantrip_mechanics::{cost_reduction, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::colored_creature_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::Green) }>],
    // "Whenever you cast a creature spell": any creature spell, not only a green one (the ruling).
    abilities: &[triggered(
        CREATURE_SPELL_YOU_CAST,
        effects::target_creature_gets_and_gains_trample::<2, 2>,
        "Whenever you cast a creature spell, target creature you control gets +2/+2 and gains trample until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::RHONASS_MONUMENT
};
