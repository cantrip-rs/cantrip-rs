use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{B}{B}: Target creature gains shadow until end of turn." (CR 602, 702.28, 611.2a)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}{B}"),
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Shadow]).0 }>,
        "{B}{B}: Target creature gains shadow until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DAUTHI_EMBRACE
};
