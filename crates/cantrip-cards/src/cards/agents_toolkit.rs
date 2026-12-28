use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This artifact enters with a +1/+1 counter, a flying counter, a deathtouch counter, and a shield counter on it." (CR 614.1c)
fn enters_with_four_counters(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    for kind in [CounterKind::PlusOne, CounterKind::Flying, CounterKind::Deathtouch, CounterKind::Shield] {
        entering.counters[kind as usize] += 1;
    }
    Ok(())
}

const ASK: Question = Question::new(
    "Move a counter",
    "move a counter from {source} onto the creature that entered?",
    "One counter of a kind you choose",
    "Move a counter",
    "Don't",
);

/// "You may move a counter from this artifact onto that creature." (CR 122.5, 608.2d): a counter of any kind it has, chosen as this
/// resolves. A counter the creature can't have is not moved (CR 122.5).
fn may_move_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(entered) = item.subject else { return Ok(()) };
    let can_move = targets::permanent(g, item.object) && targets::permanent(g, entered) && g.obj(item.object).has_counters();
    if !can_move || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    if let Some(kind) = g.choose_counter_kind(item.controller, item.object, item.object)? {
        if !g.counters_banned(entered, g.controller(entered), kind) {
            g.move_counters(item.object, entered, kind, 1);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_four_counters),
    abilities: &[
        triggered(
            triggers::CREATURE_YOU_CONTROL_ENTERS,
            may_move_a_counter,
            "Whenever a creature you control enters, you may move a counter from this artifact onto that creature.",
        ),
        ability(cost("{2}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{2}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::AGENTS_TOOLKIT
};
