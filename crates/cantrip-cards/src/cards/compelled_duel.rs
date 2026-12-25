use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 until end of turn and must be blocked this turn if able." (CR 611.2a, 509.1c): the pump and the
/// requirement are the shared `effects::target_creature_gets_and_must_be_blocked`; this card lists the requirement's rule.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_must_be_blocked::<3, 3>),
    lasting_rules: &[LastingRule { text: "It must be blocked this turn if able.", ..combat::MUST_BE_BLOCKED_THIS_TURN }],
    ..oracle::COMPELLED_DUEL
};
