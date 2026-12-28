use cantrip_api::*;
use cantrip_mechanics::{lands, statics, werewolves};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Werewolf) }>,
        statics::have_menace,
        "Werewolves you control have menace.",
    )],
    abilities: &[werewolves::TRANSFORM_AFTER_TWO_SPELLS],
    ..oracle::TERROR_OF_KRUIN_PASS
};

pub static CARD: CardDef = CardDef {
    abilities: &[werewolves::TRANSFORM_AFTER_NO_SPELLS],
    back: Some(&BACK),
    ..oracle::KRUIN_OUTLAW
};
