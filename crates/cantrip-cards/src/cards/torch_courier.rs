use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Another target creature gains haste until end of turn." (CR 701.21a, 602.2b, 702.10): haste on
/// this creature itself is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
        "Sacrifice this creature: Another target creature gains haste until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::TORCH_COURIER
};
