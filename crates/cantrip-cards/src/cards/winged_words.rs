use cantrip_api::*;
use cantrip_mechanics::{effects, you_control_a_creature_with_flying};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast if you control a creature with flying." (CR 601.2f, 118.7a): judged as the total cost is
/// determined; generic mana only, and {1} however many there are.
fn less_if_you_control_a_flyer(q: &dyn Query, spell: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if you_control_a_creature_with_flying(q, &Asker::spell(spell, player)) { CostDelta::less(1) } else { CostDelta::NONE }
}

/// "Draw two cards." (CR 121.1)
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_two),
    own_cost_changes: &[less_if_you_control_a_flyer],
    ..oracle::WINGED_WORDS
};
