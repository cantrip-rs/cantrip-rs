use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Permanents you control gain hexproof and indestructible until end of turn." (CR 611.2c, 702.11, 702.12)
    spell: spell(&[], effects::permanents_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Hexproof, Keyword::Indestructible]).0 }>),
    ..oracle::HEROIC_INTERVENTION
};
