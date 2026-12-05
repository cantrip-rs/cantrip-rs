use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Untap all nonland permanents you control." (CR 701.26b): every nonland permanent the caster controls as it resolves,
/// untapped together.
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::untap_all_nonland_permanents_you_control), ..oracle::DRAMATIC_REVERSAL };
