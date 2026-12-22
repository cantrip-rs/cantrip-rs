use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Dinosaur spells you cast cost {1} less to cast." (CR 601.2f, 118.7a)
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Dinosaur) }>],
    // "{T}: Target Dinosaur gains haste until end of turn." (CR 702.10, 611.2a)
    abilities: &[ability(
        TAP,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
        "{T}: Target Dinosaur gains haste until end of turn.",
    )
    .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Dinosaur) }>)])],
    ..oracle::OTEPEC_HUNTMASTER
};
