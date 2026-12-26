use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers::PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_your_life_total,
        "Serra Avatar's power and toughness are each equal to your life total.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE,
        effects::shuffle_this_into_its_owners_library,
        "When Serra Avatar is put into a graveyard from anywhere, shuffle it into its owner's library.",
    )],
    ..oracle::SERRA_AVATAR
};
