use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "PayToPutCounterOnAttacker",
    "pay {cost} to put a +1/+1 counter on that creature?",
    "When you do, put a +1/+1 counter on that creature",
    "Pay {cost}",
    "Don't pay",
);

/// "Whenever a creature attacks" (CR 508.1m, 603.2): each creature declared as an attacker, whoever controls it; the trigger is
/// about that creature, which "that creature" in the reflexive trigger refers to.
fn a_creature_attacks(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// "You may pay {3}. When you do, put a +1/+1 counter on that creature" (CR 603.12, 118.12): the payment is asked as the trigger
/// resolves; if it is made, the reflexive trigger goes on the stack about the same creature. It has no
/// target.
fn may_pay_then_counter_on_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{3}"), &PAY)? {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), item.subject);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, a_creature_attacks),
        may_pay_then_counter_on_that_creature,
        "Whenever a creature attacks, you may pay {3}. When you do, put a +1/+1 counter on that creature.",
    )],
    delayed: &[delayed_trigger(effects::plus_one_counter_on_that_permanent, "When you do, put a +1/+1 counter on that creature.")],
    ..oracle::ANOINTER_OF_VALOR
};
