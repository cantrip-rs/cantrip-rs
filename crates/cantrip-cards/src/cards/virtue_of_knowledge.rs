use cantrip_api::*;
use cantrip_mechanics::statics::permanent_entering_triggers_again;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// The Adventure (CR 716).
pub static VANTRESS_VISIONS: CardDef = CardDef {
    spell: spell(&[targets::YOUR_ACTIVATED_OR_TRIGGERED_ABILITY], copy::copy_target_ability),
    ..oracle::VANTRESS_VISIONS
};

/// "If a permanent entering causes a triggered ability of a permanent you control to trigger, that ability triggers an
/// additional time." (CR 603.2d)
pub static CARD: CardDef = CardDef {
    additional_triggers: &[permanent_entering_triggers_again],
    adventure: Some(&VANTRESS_VISIONS),
    ..oracle::VIRTUE_OF_KNOWLEDGE
};

pub static EXTRA: &[&CardDef] = &[&VANTRESS_VISIONS];
