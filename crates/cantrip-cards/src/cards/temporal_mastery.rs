use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Miracle {1}{U} (CR 702.94a) is the core's: the reveal as it is drawn and the linked triggered ability.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::take_an_extra_turn_and_exile_this),
    miracle: Some(mana("{1}{U}")),
    ..oracle::TEMPORAL_MASTERY
};
