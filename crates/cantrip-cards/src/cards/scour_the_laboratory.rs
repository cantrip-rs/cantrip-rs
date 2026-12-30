use cantrip_api::*;
use cantrip_mechanics::{delirium, effects};
use cantrip_oracle as oracle;

/// "Draw three cards." (CR 121.1)
fn draw_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)
}

/// "This spell costs {2} less to cast if there are four or more card types among cards in your graveyard" (CR 601.2f, 118.7a): the
/// caster's graveyard as the total cost is determined, and generic mana only.
fn two_less_with_delirium(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if delirium(q, player) { CostDelta::less(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_three),
    own_cost_changes: &[two_less_with_delirium],
    ..oracle::SCOUR_THE_LABORATORY
};
