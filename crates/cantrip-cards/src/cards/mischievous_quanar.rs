use cantrip_api::*;
use cantrip_mechanics::{copy, morph, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{U}{U}")), "Morph {1}{U}{U}")],
    abilities: &[
        ability(cost("{3}{U}{U}"), morph::turn_this_face_down, "{3}{U}{U}: Turn this creature face down."),
        triggered(
            triggers::THIS_TURNED_FACE_UP,
            copy::copy_target_spell,
            "When this creature is turned face up, copy target instant or sorcery spell. You may choose new targets for that copy.",
        )
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL]),
    ],
    ..oracle::MISCHIEVOUS_QUANAR
};
