use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_target_0, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to put counters on {subject}?", "", "Pay {cost}", "Don't pay");

/// "You may pay {G/W}. If you do, put a +1/+1 counter on it. If it's a Unicorn, put two +1/+1 counters on it instead" (CR
/// 603.2, 118.12, 608.2c): asked once as the ability resolves. What the creature is, is read then, after the payment; one that
/// has left the battlefield is a new object and gets nothing (CR 400.7).
fn may_pay_for_counters_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), creature, cost("{G/W}"), &PAY)? {
        return Ok(());
    }
    if !targets::permanent(g, creature) {
        return Ok(());
    }
    let unicorn = g.chars(creature).has_subtype(g.words(item.object).subtype(Subtype::Unicorn));
    g.add_counters(creature, CounterKind::PlusOne, if unicorn { 2 } else { 1 });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}"), exile_and_return_target_0, "{3}: Exile another target creature you control, then return it to the battlefield under its owner's control.")
            .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        triggered(
            triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
            may_pay_for_counters_on_it,
            "Whenever another creature you control enters, you may pay {G/W}. If you do, put a +1/+1 counter on it. If it's a Unicorn, put two +1/+1 counters on it instead.",
        ),
    ],
    ..oracle::EMIEL_THE_BLESSED
};
