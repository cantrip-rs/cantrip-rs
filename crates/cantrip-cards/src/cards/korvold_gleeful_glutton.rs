use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each card type among permanents you've sacrificed this turn" (CR 601.2f, 118.7a): each
/// permanent type (artifact, battle, creature, enchantment, land, planeswalker) counted once, judged as each sacrificed permanent last
/// was on the battlefield (CR 603.10a). Only the cost of casting it; its mana value stays 8.
fn less_per_permanent_type_sacrificed_this_turn(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let types = targets::PERMANENT_CARD_TYPES
        .iter()
        .filter(|&&t| history::sacrificed_this_turn(q.state(), q.history(), player, |l| l.types.has(t)))
        .count();
    CostDelta::less(types as u32)
}

/// "X is the number of permanent types among cards in your graveyard" (CR 110.4a): each of the six permanent card types once, however
/// many cards have it. Counted as the trigger resolves.
fn permanent_types_in_your_graveyard(q: &dyn Query, player: PlayerId) -> u32 {
    targets::PERMANENT_CARD_TYPES
        .iter()
        .filter(|&&t| q.graveyard_of(player).iter().any(|&id| q.chars(id).is(t)))
        .count() as u32
}

/// "Whenever Korvold deals combat damage to a player, put X +1/+1 counters on Korvold and draw X cards, where X is the number of permanent
/// types among cards in your graveyard."
fn counters_and_draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = permanent_types_in_your_graveyard(g, item.controller);
    if x > 0 {
        g.add_counters(item.object, CounterKind::PlusOne, x as i32);
        effects::draw(g, item, x)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        counters_and_draw_that_many,
        "Whenever Korvold deals combat damage to a player, put X +1/+1 counters on Korvold and draw X cards, where X is the number of permanent types among cards in your graveyard.",
    )],
    own_cost_changes: &[less_per_permanent_type_sacrificed_this_turn],
    ..oracle::KORVOLD_GLEEFUL_GLUTTON
};
