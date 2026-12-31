use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new(
    "ReturnToBattlefield",
    "pay {X}?",
    "When you do, return target creature card with mana value X from your graveyard to the battlefield with a corpse counter on it",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "Whenever Isareth attacks, you may pay {X}. When you do, ..." X is chosen as it is paid (CR 107.3f), 0 included; the reflexive
/// ability (CR 603.12) triggers carrying X, its target chosen then.
fn pay_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_x_then_when_you_do(g, item, &CARD, &PAY_X, Target::None)
}

/// "Target creature card with mana value X from your graveyard" (CR 115.1, 202.3): the X that was paid, which the reflexive ability
/// carries (`Query::event_data`). An {X} in the card's own mana cost is 0 in a graveyard (CR 107.3g).
fn creature_card_with_mana_value_x_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature]) && matches!(t, Target::Object(id) if q.mana_value(id) == q.event_data()[0])
}

/// "Return target creature card ... to the battlefield with a corpse counter on it. If that creature would leave the battlefield,
/// exile it instead of putting it anywhere else." (CR 122.6, 614.1a, 400.7): the replacement is the effect's own, so it holds without
/// the counter and without Isareth, and ends with that object. The target gone nothing happens (CR 608.2b).
fn return_it_with_a_corpse_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield_with_counters(card, item.controller, false, &[(CounterKind::Corpse, 1)])?;
    if g.is_on_battlefield(returned) {
        g.exile_on_leave(returned);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        pay_x,
        "Whenever Isareth attacks, you may pay {X}. When you do, return target creature card with mana value X from your graveyard to the battlefield with a corpse counter on it. If that creature would leave the battlefield, exile it instead of putting it anywhere else.",
    )],
    delayed: &[delayed_trigger(
        return_it_with_a_corpse_counter,
        "When you do, return target creature card with mana value X from your graveyard to the battlefield with a corpse counter on it. If that creature would leave the battlefield, exile it instead of putting it anywhere else.",
    )
    .targets(&[target(creature_card_with_mana_value_x_in_your_graveyard)])],
    ..oracle::ISARETH_THE_AWAKENER
};
