use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent chooses a creature they control. Other creatures they control can't block this turn." (CR 608.2d, 509.1b).
/// The shared function and rule are Eunuchs' Intrigues's too (`effects::target_opponent_chooses_a_creature_others_cant_block`).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_opponent_chooses_a_creature_others_cant_block),
    lasting_rules: &[effects::OTHER_CREATURES_THEY_CONTROL_CANT_BLOCK],
    ..oracle::GOBLIN_WAR_CRY
};
