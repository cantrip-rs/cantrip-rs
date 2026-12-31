use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to put six +1/+1 counters on Vorosh?", "", "Pay {cost}", "Don't pay");

/// "You may pay {2}{G}. If you do, put six +1/+1 counters on Vorosh" (CR 603.2, 118.12, 122.1): the controller decides as the
/// trigger resolves; the counters go on this creature.
fn may_pay_for_six_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}{G}"), &PAY)? {
        g.add_counters(item.object, CounterKind::PlusOne, 6);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        may_pay_for_six_counters,
        "Whenever Vorosh deals combat damage to a player, you may pay {2}{G}. If you do, put six +1/+1 counters on Vorosh.",
    )],
    ..oracle::VOROSH_THE_HUNTER
};
