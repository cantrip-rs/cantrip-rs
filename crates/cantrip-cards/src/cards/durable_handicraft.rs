use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control enters, you may pay {1}. If you do, put a +1/+1 counter on that creature." (CR 603.12,
/// 118.12). The controller is asked as the ability resolves; a creature that has left the battlefield by then gets nothing.
fn pay_for_counter_on_entering_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_FOR_COUNTER)? {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    Ok(())
}

static PAY_FOR_COUNTER: Question =
    Question::new("EnterCounter", "pay {cost} to put a +1/+1 counter on the creature that entered?", "", "Pay {cost}", "Don't pay");

/// "{5}{G}, Sacrifice this enchantment: Put a +1/+1 counter on each creature you control."
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::CREATURE_YOU_CONTROL_ENTERS, pay_for_counter_on_entering_creature, "Whenever a creature you control enters, you may pay {1}. If you do, put a +1/+1 counter on that creature."),
        ability(cost("{5}{G}").and(SACRIFICE_THIS), effects::plus_one_counter_on_each_creature_you_control, "{5}{G}, Sacrifice this enchantment: Put a +1/+1 counter on each creature you control."),
    ],
    ..oracle::DURABLE_HANDICRAFT
};
