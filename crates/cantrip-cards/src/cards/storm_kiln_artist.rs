use cantrip_api::*;
use cantrip_mechanics::statics::{itself, plus_per_artifact_you_control};
use cantrip_mechanics::{tokens, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// The Treasure its magecraft makes.
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

pub static CARD: CardDef = CardDef {
    // "This creature gets +1/+0 for each artifact you control." (CR 613.4c)
    statics: &[static_ability(Layer::PtModify, itself, plus_per_artifact_you_control::<1, 0>, "This creature gets +1/+0 for each artifact you control.")],
    // "Magecraft — Whenever you cast or copy an instant or sorcery spell, create a Treasure token." (CR 207.2c, 603.2, 111.10a)
    abilities: &[triggered(
        MAGECRAFT,
        tokens::create_a_treasure,
        "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, create a Treasure token.",
    )],
    ..oracle::STORM_KILN_ARTIST
};
