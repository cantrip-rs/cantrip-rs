use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, discard X cards. Firestorm deals X damage to each of X targets." (CR 107.3a,
/// 118.8, 601.2b-c, 608.2b): X is announced, that many cards are discarded and that many targets chosen; each target still
/// legal takes X damage, all dealt together.
pub static CARD: CardDef = CardDef {
    additional_cost: Some(discard_x_cards()),
    spell: spell(&[targets::ANY.counted()], effects::x_damage_to_each_target),
    ..oracle::FIRESTORM
};
