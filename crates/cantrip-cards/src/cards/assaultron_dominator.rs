use cantrip_api::*;
use cantrip_mechanics::{choose, effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyForACounter", "pay {cost} to put a counter of your choice on the attacking creature?", "", "Pay {cost}", "Don't pay");

/// "You may pay {E}. If you do, put your choice of a +1/+1, first strike, or trample counter on that creature." (CR 118.12, 122.1b): the
/// kind is chosen as this resolves; the creature is the one that attacked.
fn may_pay_for_a_counter_on_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(1), &PAY)?
        && let Some(kind) = choose::counter_kind(g, item, &[CounterKind::PlusOne, CounterKind::FirstStrike, CounterKind::Trample])?
    {
        g.add_counters(creature, kind, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_an_artifact_creature),
            may_pay_for_a_counter_on_that_creature,
            "Whenever an artifact creature you control attacks, you may pay {E}. If you do, put your choice of a +1/+1, first strike, or trample counter on that creature.",
        ),
    ],
    ..oracle::ASSAULTRON_DOMINATOR
};
