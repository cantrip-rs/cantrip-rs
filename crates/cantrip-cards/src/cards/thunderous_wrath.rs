use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Thunderous Wrath deals 5 damage to any target." Miracle {R} (CR 702.94a) is the core's: the reveal as it is drawn and
/// the linked triggered ability.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<5>),
    miracle: Some(mana("{R}")),
    ..oracle::THUNDEROUS_WRATH
};
