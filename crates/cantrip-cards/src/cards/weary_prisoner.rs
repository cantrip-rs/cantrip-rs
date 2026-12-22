use cantrip_api::*;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_oracle as oracle;

/// The nightbound face: "This creature attacks each combat if able." (CR 508.1d): a requirement the static gives this creature
/// alone, as on Ares, God of War. Nightbound is the core's, read from the card's JSON.
pub static BACK: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    ..oracle::WRATHFUL_JAILBREAKER
};

/// The daybound face: Defender and daybound are the core's, read from the card's JSON, so nothing is left to write.
pub static CARD: CardDef = CardDef {
    back: Some(&BACK),
    ..oracle::WEARY_PRISONER
};
