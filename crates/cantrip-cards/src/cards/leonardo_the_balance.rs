use cantrip_api::*;
use cantrip_mechanics::effects::{ask_may, counters_on_creatures_you_control, creatures_you_control_gain_until_end_of_turn};
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "PutCounters",
    "put a +1/+1 counter on each creature you control?",
    "Only once each turn",
    "Put counters",
    "Don't",
);

/// "Whenever a token you control enters" (CR 603.6a): not at all once its controller has put counters with it this turn (CR 603.2h).
fn token_enters_unless_done(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    triggers::token_you_control_enters(q, me, event)
}

/// "You may put a +1/+1 counter on each creature you control. Do this only once each turn" (CR 603.2h): only a yes uses it up, and a
/// second one waiting on the stack then does nothing.
fn may_put_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().done_by(item) || !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.note_done(item);
    counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Partner—Character select" is a rule of deck construction (CR 702.124), which the game does not check.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, token_enters_unless_done),
            may_put_counters,
            "Whenever a token you control enters, you may put a +1/+1 counter on each creature you control. Do this only once each turn.",
        ),
        ability(
            cost("{W}{U}{B}{R}{G}"),
            creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Menace, Keyword::Trample, Keyword::Lifelink]).0 }>,
            "{W}{U}{B}{R}{G}: Creatures you control gain menace, trample, and lifelink until end of turn.",
        ),
    ],
    ..oracle::LEONARDO_THE_BALANCE
};
