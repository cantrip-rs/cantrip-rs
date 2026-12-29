use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, discard X cards. Exile X target attacking creatures." (CR 601.2b, 701.9a, 701.13a,
/// 107.3i, 608.2b): X is announced with the additional cost, the cards discarded then, and the targets are X attacking creatures;
/// each still legal as the spell resolves is exiled together (`effects::exile_targets`).
pub static CARD: CardDef = CardDef {
    additional_cost: Some(discard_x_cards()),
    spell: spell(&[targets::ATTACKING_CREATURE.counted()], effects::exile_targets),
    ..oracle::VENGEFUL_DREAMS
};
