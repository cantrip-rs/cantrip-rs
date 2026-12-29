use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// Morph {2} (CR 702.37). "{T}: Add {G}, {U}, or {R}" is a mana ability (CR 605.1a); the trigger is
/// none, as turning a creature face up is no mana ability, so it uses the stack (CR 605.1b).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}")), "Morph {2}")],
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Green, Color::Blue, Color::Red]), "{T}: Add {G}, {U}, or {R}."),
        triggered(
            triggers::THIS_TURNED_FACE_UP,
            effects::add_one_each_of_three_kinds::<{ Mana::G as u8 }, { Mana::U as u8 }, { Mana::R as u8 }>,
            "When this creature is turned face up, add {G}{U}{R}.",
        )
        .produces_mana(),
    ],
    ..oracle::RATTLECLAW_MYSTIC
};
