use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ATTACKS_ALONE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_ATTACKS_ALONE,
        effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
        "Whenever a creature you control attacks alone, it gains indestructible until end of turn.",
    )],
    ..oracle::PEGGY_CARTER_SECRET_AGENT
};
