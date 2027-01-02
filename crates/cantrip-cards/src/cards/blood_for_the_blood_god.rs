use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each creature that died this turn." (CR 601.2f, 700.4): any player's, tokens too, and only
/// generic mana (CR 118.7a; the ruling, 2022-10-07: {B}{B}{R} is always paid).
fn less_for_each_creature_that_died(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(history::creatures_died_this_turn(q, None) as u32)
}

/// "Discard your hand, then draw eight cards. Blood for the Blood God! deals 8 damage to each opponent. Exile Blood for the Blood
/// God!" (CR 608.2c): in that order; the spell exiles itself as it resolves, so it never reaches a graveyard.
fn discard_draw_damage_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_hand_then_draw(g, item, 8)?;
    g.end_sentence();
    effects::damage_each_opponent(g, item, 8);
    g.end_sentence();
    effects::exile_this(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], discard_draw_damage_and_exile),
    own_cost_changes: &[less_for_each_creature_that_died],
    ..oracle::BLOOD_FOR_THE_BLOOD_GOD
};
