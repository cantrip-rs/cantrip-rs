use cantrip_api::*;
use cantrip_mechanics::statics::{have_deathtouch, your_other_creatures_with_plus_one_counters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_other_creatures_with_plus_one_counters,
        have_deathtouch,
        "Each other creature you control with a +1/+1 counter on it has deathtouch.",
    )],
    ..oracle::BUSHMASTER_COILED_HENCHMAN
};
