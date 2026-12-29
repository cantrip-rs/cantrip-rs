use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever you investigate for the first time each turn" (CR 701.16a, 603.2): its controller investigated, and had not before this
/// turn - the history is as it was just before this event, so an investigation made before Erdwal Illuminator was there counts, and
/// the additional one it gives is never a first. Creating a Clue token without investigating is not the event.
fn you_investigate_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let by_you = |event: &Event| matches!(*event, Event::Investigated { player, .. } if player == me.controller);
    if by_you(event) && !q.history().select(EventQuery::kind(EventMask::INVESTIGATED).this_turn()).any(|r| by_you(&r.event)) {
        return Fired::PLAIN;
    }
    None
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::INVESTIGATED, you_investigate_for_the_first_time_each_turn).for_the_first_time(),
        |g, item| tokens::investigate(g, item.controller),
        "Whenever you investigate for the first time each turn, investigate an additional time.",
    )],
    ..oracle::ERDWAL_ILLUMINATOR
};
pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
