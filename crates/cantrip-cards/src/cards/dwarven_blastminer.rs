use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonbasic land" (CR 701.8a): the target must be a nonbasic land, so a basic is refused on activation.
/// The {2}{R} and {T} costs are paid together. Morph {R} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{R}")), "Morph {R}")],
    abilities: &[ability(
        cost("{2}{R}").and(TAP),
        effects::destroy_first_target,
        "{2}{R}, {T}: Destroy target nonbasic land.",
    )
    .targets(&[targets::NONBASIC_LAND])],
    ..oracle::DWARVEN_BLASTMINER
};
