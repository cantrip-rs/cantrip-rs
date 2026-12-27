use cantrip_api::*;
use cantrip_mechanics::effects::{ask_may, ask_may_draw};
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::triggers::{creature_you_control_with_a_counter_deals_combat_damage_to_player, BEGINNING_OF_YOUR_COMBAT};
use cantrip_mechanics::{counters, targets};
use cantrip_oracle as oracle;

const MOVE: Question = Question::new(
    "MoveCounters",
    "move a counter from the first creature onto the second?",
    "The counter comes off the first target and goes on the second",
    "Move the counter",
    "Don't",
);

const DRAW_AND_PROLIFERATE: Question = Question::new(
    "Draw",
    "draw a card and proliferate?",
    "Both happen, and only once each turn",
    "Draw and proliferate",
    "Don't",
);

/// "A second target creature you control" (CR 115.1): yours, and not the creature the first target chose.
fn second_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_YOU_CONTROL.filter)(q, asker, t) && !q.chosen_targets().contains(&t)
}

/// "You may move a counter from target creature you control onto a second target creature you control" (CR 122.5, 608.2d):
/// asked as the ability resolves. With either target illegal by now (CR 608.2b) or no counter on the first, nothing can move,
/// so nothing is asked.
fn may_move_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(from), Some(_)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    if !g.obj(from).has_counters() || !ask_may(g, item.controller, item.object, Purpose::Ask(&MOVE))? {
        return Ok(());
    }
    counters::move_a_counter_from_first_target_onto_second(g, item)
}

/// "Whenever one or more creatures you control with counters on them deal combat damage to a player ... Do this only once
/// each turn" (CR 603.2c, 603.2h): one trigger for each player damaged, and none once its controller has drawn and
/// proliferated with it this turn.
fn creature_with_a_counter_hits_unless_done(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    creature_you_control_with_a_counter_deals_combat_damage_to_player(q, me, event)
}

/// "You may draw a card and proliferate. Do this only once each turn." (CR 603.2h, 608.2d, 121.3): one choice for both, so
/// a player who can't draw a card can't make it. The action is taken once it is chosen (Screeching Scorchbeast's ruling of
/// 2024-03-08 on the same "do this only once each turn"), so a draw something replaced (Notion Thief) spends it too: the
/// proliferate still happens (CR 608.2c). A second trigger already waiting finds it done and asks nothing.
fn may_draw_and_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().done_by(item) || !ask_may_draw(g, item.controller, item.object, 1, &DRAW_AND_PROLIFERATE)? {
        return Ok(());
    }
    g.note_done(item);
    g.draw(item.controller, 1);
    g.proliferate(item.controller, item.object)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            may_move_a_counter,
            "At the beginning of combat on your turn, you may move a counter from target creature you control onto a second target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL, target(second_creature_you_control)]),
        triggered(
            when_asked(EventMask::DAMAGE, creature_with_a_counter_hits_unless_done),
            may_draw_and_proliferate,
            "Cheer \u{2014} Whenever one or more creatures you control with counters on them deal combat damage to a player, you may draw a card and proliferate. Do this only once each turn.",
        )
        .sums_per_subject(),
    ],
    ..oracle::TIDUS_YUNAS_GUARDIAN
};
