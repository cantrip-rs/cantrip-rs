use cantrip_api::*;
use cantrip_mechanics::{history::times_tapped_this_turn, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control becomes tapped during your turn, if it's the first time that creature has become tapped
/// this turn": the active player is this ability's controller, and the creature is theirs. A trigger sees the history as it
/// was just before its event, so the first time is when no tap is recorded yet.
fn creature_you_control_becomes_tapped_first_time(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_you_control_becomes_tapped(q, me, event)
        .filter(|fired| q.state().turn.active == me.controller && fired.subject.object().is_some_and(|c| times_tapped_this_turn(q, c) == 0))
}

/// The intervening "if" is checked again as the ability resolves (CR 603.4): the tap that triggered it is the only one this
/// turn.
fn untap_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        if times_tapped_this_turn(g, creature) == 1 {
            g.untap(creature);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TAPPED, creature_you_control_becomes_tapped_first_time),
        untap_it,
        "Whenever a creature you control becomes tapped during your turn, if it's the first time that creature has become tapped this turn, untap it.",
    )],
    ..oracle::CAPTAIN_AMERICA_LIVING_LEGEND
};
