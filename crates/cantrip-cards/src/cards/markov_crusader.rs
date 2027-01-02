use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_you_control_another::<{ lands::sub(Subtype::Vampire) }>,
        statics::have_haste,
        "This creature has haste as long as you control another Vampire.",
    )],
    ..oracle::MARKOV_CRUSADER
};
