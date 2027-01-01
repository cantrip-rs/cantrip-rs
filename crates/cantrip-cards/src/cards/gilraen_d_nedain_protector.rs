use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ReturnExiledNow",
    "return it to the battlefield now?",
    "If you don't, it returns at the next end step with a vigilance counter and a lifelink counter on it",
    "Return it now",
    "Wait for the end step",
);

/// "Exile another target creature you control. You may return that card to the battlefield under its owner's control. If you
/// don't, at the beginning of the next end step, return that card ..." (CR 608.2c, 118.12, 603.7): the may is asked of the
/// ability's controller, and the delayed ability is set up only if they decline, or can't return it (CR 608.2d). Every card a merged permanent became is "that
/// card" (CR 731.3c). An exile an effect sent elsewhere leaves nothing to return (CR 400.7).
fn exile_then_return_now_or_later(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled: Vec<ObjectId> = g.exile_all(&[creature]).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    if exiled.is_empty() { return Ok(()) };
    g.end_sentence();
    let entering: Vec<(ObjectId, PlayerId)> = exiled.iter().map(|&card| (card, g.obj(card).owner)).collect();
    if effects::ask_may_enter(g, item.controller, item.object, &entering, Purpose::Ask(&ASK))? {
        g.put_all_onto_battlefield(&entering)?;
    } else {
        delayed::at_next_end_step_about(g, item, 0, &exiled);
    }
    Ok(())
}

/// "... return that card to the battlefield under its owner's control with a vigilance counter and a lifelink counter on it"
/// (CR 122.6).
fn return_with_vigilance_and_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::return_exiled_with_counters(g, item, &[(CounterKind::Vigilance, 1), (CounterKind::Lifelink, 1)])
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP),
        exile_then_return_now_or_later,
        "{2}, {T}: Exile another target creature you control. You may return that card to the battlefield under its owner's control. If you don't, at the beginning of the next end step, return that card to the battlefield under its owner's control with a vigilance counter and a lifelink counter on it.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    delayed: &[delayed_trigger(
        return_with_vigilance_and_lifelink,
        "At the beginning of the next end step, return that card to the battlefield under its owner's control with a vigilance counter and a lifelink counter on it.",
    )],
    ..oracle::GILRAEN_D_NEDAIN_PROTECTOR
};
