use cantrip_api::*;
use cantrip_mechanics::{effects::plus_one_counter_on_each_other_creature_of_subtype_you_control, lands, megamorph, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, put a +1/+1 counter on each other Dragon creature you control" (CR 702.37e, 122.1): the
/// Dragon counter the shared helper makes, read as it resolves; this creature is not one of them. Megamorph {5}{B}{B} (CR 702.37b).
pub static CARD: CardDef = CardDef {
    ways: &[megamorph::way(Cost::mana(mana("{5}{B}{B}")), "Megamorph {5}{B}{B}")],
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        plus_one_counter_on_each_other_creature_of_subtype_you_control::<{ lands::sub(Subtype::Dragon) }>,
        "When this creature is turned face up, put a +1/+1 counter on each other Dragon creature you control.",
    )],
    ..oracle::ACID_SPEWER_DRAGON
};
