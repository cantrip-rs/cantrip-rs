use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const MAY_PUT_A_CHARGE_COUNTER: Question = Question::new("Counter", "put a charge counter on this creature?", "Chosen as Surrakar Spellblade's ability resolves", "Put a counter", "Don't");

const MAY_DRAW_THE_COUNTERS: Question = Question::new("Draw", "draw a card for each charge counter on this creature?", "One for each charge counter on it", "Draw", "Don't draw");

/// "Whenever you cast an instant or sorcery spell, you may put a charge counter on this creature" (CR 122.1, 603.2): asked of the
/// controller as it resolves (CR 608.2d).
fn may_put_a_charge_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_PUT_A_CHARGE_COUNTER))? {
        g.add_counters(item.object, CounterKind::Charge, 1);
    }
    Ok(())
}

/// "You may draw X cards, where X is the number of charge counters on it" (CR 121.3, 608.2h): X is the counters as the ability
/// resolves, or as it last was if it has left the battlefield (its ruling); with none there is nothing to offer.
fn may_draw_a_card_per_charge_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters(CounterKind::Charge).max(0) as u32;
    if x > 0 {
        effects::may_draw(g, item.controller, item.object, x, &MAY_DRAW_THE_COUNTERS)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            may_put_a_charge_counter,
            "Whenever you cast an instant or sorcery spell, you may put a charge counter on this creature.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            may_draw_a_card_per_charge_counter,
            "Whenever this creature deals combat damage to a player, you may draw X cards, where X is the number of charge counters on it.",
        ),
    ],
    ..oracle::SURRAKAR_SPELLBLADE
};
