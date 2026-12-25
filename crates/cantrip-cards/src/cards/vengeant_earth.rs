use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature or land you control becomes a 4/4 Elemental creature with haste in addition to its other types until end of turn.
/// It must be blocked this turn if able." (CR 613.1d, 613.4b, 509.1c, 611.2a): the animation and the requirement are the shared
/// `effects::target_becomes_4_4_elemental_with_haste_that_must_be_blocked`; this card lists the requirement's rule.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_LAND_YOU_CONTROL], effects::target_becomes_4_4_elemental_with_haste_that_must_be_blocked),
    lasting_rules: &[LastingRule { text: "It must be blocked this turn if able.", ..combat::MUST_BE_BLOCKED_THIS_TURN }],
    ..oracle::VENGEANT_EARTH
};
