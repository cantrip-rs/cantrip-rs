use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +5/+5 until end of turn and must be blocked this turn if able." (CR 611.2a, 509.1c): the pump and the
/// requirement are the shared `effects::target_creature_gets_and_must_be_blocked`; this card lists the requirement's rule.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_must_be_blocked::<5, 5>),
    lasting_rules: &[LastingRule { text: "It must be blocked this turn if able.", ..combat::MUST_BE_BLOCKED_THIS_TURN }],
    ..oracle::EMERGENT_GROWTH
};
