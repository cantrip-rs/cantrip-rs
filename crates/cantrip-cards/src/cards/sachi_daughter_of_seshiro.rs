use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Shamans" without "creature" is every permanent of that type (CR 109.2), and Sachi is one.
    delayed: &[mana_ability(TAP, add_n(Mana::G, 2), "{T}: Add {G}{G}.")],
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Snake) }>,
            statics::plus_pt::<0, 1>,
            "Other Snake creatures you control get +0/+1.",
        ),
        static_ability(
            Layer::Ability,
            statics::your_of_subtype::<{ lands::sub(Subtype::Shaman) }>,
            statics::grant_delayed_ability,
            "Shamans you control have \"{T}: Add {G}{G}.\"",
        ),
    ],
    ..oracle::SACHI_DAUGHTER_OF_SESHIRO
};
