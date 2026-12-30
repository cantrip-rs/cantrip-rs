use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Fathomless descent - This spell costs {1} less to cast for each permanent card in your graveyard." (CR 207.2c, 601.2f,
/// 118.7a, 110.4a): counted as the cost is determined, generic mana only.
fn costs_one_less_for_each_permanent_card(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(targets::permanent_cards_in_graveyard(q, player) as u32)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[costs_one_less_for_each_permanent_card],
    abilities: &[triggered(
        triggers::YOU_SACRIFICE_ANOTHER_PERMANENT,
        effects::draw_a_card,
        "Whenever you sacrifice another permanent, draw a card.",
    )],
    ..oracle::TECTON_MALIGNANT_RUIN
};
