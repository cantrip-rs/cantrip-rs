use cantrip_api::*;
use cantrip_mechanics::{effects, lands, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to put +1/+1 counters on target Shrine?", "One for each Shrine you control", "Pay {cost}", "Don't pay");

/// "Put a +1/+1 counter on target Shrine for each Shrine you control" (CR 603.12, 608.2h): the Shrines are counted as this
/// reflexive ability resolves.
fn a_counter_for_each_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let shrines = permanents_with_subtype_you_control(g, item.controller, shrine);
    g.add_counters(target, CounterKind::PlusOne, shrines as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{1}"), &PAY),
        "At the beginning of your end step, you may pay {1}. When you do, put a +1/+1 counter on target Shrine for each Shrine you control.",
    )],
    delayed: &[delayed_trigger(a_counter_for_each_shrine, "When you do, put a +1/+1 counter on target Shrine for each Shrine you control.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Shrine) }>)])],
    ..oracle::GO_SHINTAI_OF_BOUNDLESS_VIGOR
};
