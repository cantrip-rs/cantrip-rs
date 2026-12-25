//! Tribute (CR 702.104): "As this creature enters, choose an opponent. That player may put an additional N +1/+1 counters on it
//! as it enters." The linked ability is "When this creature enters, if tribute wasn't paid, ..." (CR 702.104b).
//!
//! A card with tribute has `enters: Some(tribute::enters::<N>)` and `labels: tribute::LABELS`, and its trigger is
//! `triggered(triggers::THIS_ENTERS, ...)` with `.condition(tribute::was_not_paid)`.

use crate::choose;
use cantrip_api::*;

/// What a creature with tribute keeps of its own entry (`Entering::chosen_option`), in the order of `PAID` and `NOT_PAID`.
pub const LABELS: &[&str] = &["Tribute was paid", "Tribute wasn't paid"];
const PAID: u8 = 0;
const NOT_PAID: u8 = 1;

/// The opponent's question, `Question::amount` the counters.
const TRIBUTE: Question = Question::new(
    "Tribute",
    "pay tribute by putting its +1/+1 counters on it?",
    "If you don't, its \"if tribute wasn't paid\" ability triggers",
    "Pay tribute",
    "Don't pay",
)
.by_rule()
.no_default();

/// "Tribute N" (CR 702.104a), as the creature enters (CR 614.1c, 614.12a): the player it enters under chooses one of their
/// opponents, whoever put it onto the battlefield, and that opponent says whether to put `N` +1/+1 counters on it. That opponent
/// puts them (CR 122.6a; the ruling), which `Entering::counters_by_another` says. An opponent may agree though the counters can't
/// be put on it; it then enters without them and tribute wasn't paid (CR 702.104b). With no opponent in the game nobody pays.
pub fn enters<const N: i32>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let card = g.enters_linked(entering).text;
    let not_paid = ChosenOption { card, index: NOT_PAID };
    entering.chosen_option = Some(not_paid);
    let opponents = g.state().opponents(entering.controller).collect();
    let verb = "may put that many +1/+1 counters on it";
    let Some(opponent) = choose::player(g, entering.controller, entering.object, opponents, verb, N as u32)? else { return Ok(()) };
    if g.ask(opponent, RequestKind::May { source: entering.object, purpose: Purpose::Ask(const { &TRIBUTE.amount(N as u8) }) })? == Answer::Yes {
        let mut counts = [0; CounterKind::COUNT];
        counts[CounterKind::PlusOne as usize] = N;
        entering.counters[CounterKind::PlusOne as usize] += N;
        entering.counters_by_another = Some(CountersByAnother { by: opponent, counts, if_none: Some(not_paid) });
        entering.chosen_option = Some(ChosenOption { card, index: PAID });
    }
    Ok(())
}

/// The intervening "if tribute wasn't paid" (CR 603.4, 702.104b) as an `AbilityDef::condition`: what the permanent keeps of its
/// own entry, so it reads the same as the ability triggers and as it resolves, wherever the creature is by then, and a copy or
/// the card come back answers for its own entry (CR 707.2, 400.7).
pub fn was_not_paid(q: &dyn Query, asker: &Asker) -> bool {
    q.state().chosen_option(q.linked_to(asker)).is_none_or(|c| c.index != PAID)
}
