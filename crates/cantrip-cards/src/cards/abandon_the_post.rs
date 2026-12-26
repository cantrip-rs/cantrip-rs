use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Up to two target creatures can't block this turn." (CR 509.1b, 608.2b): each target still legal as the spell resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::each_target_cant_block_this_turn),
    ways: &[flashback::way(cost("{3}{R}"), "Flashback {3}{R}")],
    ..oracle::ABANDON_THE_POST
};
