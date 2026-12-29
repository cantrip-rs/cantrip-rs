use cantrip_api::*;
use cantrip_mechanics::effects::{ask_may, counters_on_creatures_you_control};
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("GainLife", "put that many +1/+1 counters on each creature you control?", "One counter for each life gained, on each of your creatures  ·  only once each turn", "Put counters", "Don't");

/// "Whenever you gain life" (CR 603.2c): the amount gained is the trigger's `data[0]`. Not at all once its controller has put
/// counters with it this turn (CR 603.2h, the 2021-06-18 rulings).
fn you_gain_life_unless_done(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    triggers::you_gain_life(q, me, event)
}

/// "You may put that many +1/+1 counters on each creature you control. Do this only once each turn." Only a yes uses it up; a
/// second instance waiting on the stack then does nothing.
fn may_put_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().done_by(item) || !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.note_done(item);
    counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, item.data[0] as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::LIFE_CHANGE, you_gain_life_unless_done),
        may_put_counters,
        "Whenever you gain life, you may put that many +1/+1 counters on each creature you control. Do this only once each turn.",
    )],
    ..oracle::NYKTHOS_PARAGON
};
