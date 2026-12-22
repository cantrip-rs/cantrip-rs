use cantrip_api::*;
use cantrip_mechanics::statics::{creature_dying_triggers_again, have_vigilance_and_lifelink, your_creature_tokens};
use cantrip_oracle as oracle;

/// "If a creature dying causes a triggered ability of a permanent you control to trigger, that ability triggers an
/// additional time." (CR 603.2d)
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_creature_tokens, have_vigilance_and_lifelink, "Creature tokens you control have vigilance and lifelink.")],
    additional_triggers: &[creature_dying_triggers_again],
    ..oracle::TEYSA_KARLOV
};
