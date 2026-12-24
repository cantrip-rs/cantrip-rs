use cantrip_api::*;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you scry, if Legolas is tapped, you may untap it. Do this only once each turn." (CR 603.4, 701.22): the intervening
/// "if" is checked as the trigger happens and again as it resolves, and the untap is not offered once the controller has untapped
/// it this turn (`may_untap_once_each_turn`).
fn you_scry_while_tapped_once_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if !q.obj(me.source).tapped || done_this_turn(q, me) {
        return None;
    }
    triggers::you_scry(q, me, event)
}

static UNTAP_QUESTION: Question = Question::new("UntapLegolas", "untap Legolas?", "", "Untap it", "Leave it tapped");

/// "You may untap it" (CR 603.2h, 603.4, 701.26b): the intervening "if" is checked again as it resolves, and the controller is asked
/// only then. Untapping it is what counts as this turn's use (the rulings: a declined untap leaves the ability free to trigger again
/// the next time the condition is met), so the use is recorded only once it untaps.
fn may_untap_once_each_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.obj(item.object).tapped || g.history().done_by(item) {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&UNTAP_QUESTION))? {
        g.untap(item.object);
        g.note_done(item);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SCRIED, you_scry_while_tapped_once_each_turn),
            may_untap_once_each_turn,
            "Whenever you scry, if Legolas is tapped, you may untap it. Do this only once each turn.",
        ),
        triggered(
            triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
            effects::plus_one_counter_on_this,
            "Whenever a creature an opponent controls dies, put a +1/+1 counter on Legolas.",
        ),
    ],
    ..oracle::LEGOLAS_COUNTER_OF_KILLS
};
