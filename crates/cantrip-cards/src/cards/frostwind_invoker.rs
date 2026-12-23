use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{8}: Creatures you control gain flying until end of turn." (CR 611.2c, 702.9)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{8}"),
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>,
        "{8}: Creatures you control gain flying until end of turn.",
    )],
    ..oracle::FROSTWIND_INVOKER
};
