use cantrip_api::*;
use cantrip_mechanics::{fight, statics, targets, triggers, your_creatures_have_total_power_at_least};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::have_haste, "Creatures you control have haste.")],
    // Formidable's "if" is intervening (CR 603.4): checked as the attack trigger and again as it resolves.
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        fight::first_target_fights_second,
        "Formidable \u{2014} Whenever you attack, if creatures you control have total power 8 or greater, target attacking creature you control fights up to one target creature you don't control.",
    )
    .condition(your_creatures_have_total_power_at_least::<8>)
    .targets(&[targets::ATTACKING_CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL.optional()])],
    ..oracle::GIMLIS_RECKLESS_MIGHT
};
