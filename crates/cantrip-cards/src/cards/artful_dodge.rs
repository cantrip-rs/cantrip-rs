use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Target creature can't be blocked this turn." (CR 509.1b, 611.2a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_cant_be_blocked_this_turn),
    ways: &[flashback::way(cost("{U}"), "Flashback {U}")],
    ..oracle::ARTFUL_DODGE
};
