use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature blocks this turn if able." (CR 509.1c): any creature may be the target, the controller's own included.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_blocks_this_turn_if_able),
    ..oracle::CULLING_MARK
};
