use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target Dinosaur" (CR 115.1c, 205.3m): a permanent of any controller with the creature type Dinosaur as the layers made it, the
/// type read through the Huntmaster's words (CR 612.2).
fn dinosaur(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Dinosaur])
}

pub static CARD: CardDef = CardDef {
    // "Dinosaur spells you cast cost {1} less to cast." (CR 601.2f, 118.7a)
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Dinosaur) }>],
    // "{T}: Target Dinosaur gains haste until end of turn." (CR 702.10, 611.2a)
    abilities: &[ability(
        TAP,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
        "{T}: Target Dinosaur gains haste until end of turn.",
    )
    .targets(&[target(dinosaur)])],
    ..oracle::OTEPEC_HUNTMASTER
};
