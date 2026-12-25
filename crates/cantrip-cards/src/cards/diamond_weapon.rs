use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each permanent card in your graveyard" (CR 601.2f, 118.7a, 110.4a): counted as the
/// cost is determined, the cards as they are in the graveyard; only the cost of casting it, its mana value unchanged (CR 118.7).
fn costs_one_less_for_each_permanent_card(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(targets::permanent_cards_in_graveyard(q, player) as u32)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[costs_one_less_for_each_permanent_card],
    // "Immune — Prevent all combat damage that would be dealt to Diamond Weapon" (CR 615.1, 207.2c).
    preventions: &[prevention::ALL_COMBAT_DAMAGE_TO_THIS],
    ..oracle::DIAMOND_WEAPON
};
