use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you're dealt damage, put that many charge counters on this artifact" (CR 120.3, 122.1): the amount of damage dealt to
/// its controller, as the trigger saw it.
fn put_that_many_charge_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Charge, item.matched_damage_amount() as i32);
    Ok(())
}

/// "At the beginning of each upkeep, you may remove a charge counter from this artifact. If you do, you gain 1 life" (CR 118.12,
/// 119.3): every upkeep, and the life goes to this artifact's controller.
fn remove_charge_counter_gain_one_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !targets::permanent(g, item.object) || g.obj(item.object).counters(CounterKind::Charge) == 0 {
        return Ok(());
    }
    let paid = g.may_pay(g.item_asker(item, item.controller), item.object, remove_counters(CounterKind::Charge, 1), &PAY)?;
    g.end_sentence();
    if paid {
        g.gain_life(item.controller, 1);
    }
    Ok(())
}

static PAY: Question = Question::new(
    "RemoveACounter",
    "remove a charge counter from this artifact?",
    "If you do, you gain 1 life",
    "Remove a counter",
    "Keep it",
);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_ARE_DEALT_DAMAGE,
            put_that_many_charge_counters,
            "Whenever you're dealt damage, put that many charge counters on this artifact.",
        )
        .damage_amount(),
        triggered(
            triggers::EACH_UPKEEP,
            remove_charge_counter_gain_one_life,
            "At the beginning of each upkeep, you may remove a charge counter from this artifact. If you do, you gain 1 life.",
        ),
    ],
    ..oracle::SUN_DROPLET
};
