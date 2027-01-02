use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature dies during your turn" (CR 700.4, 603.2, 603.10a): part of the trigger event, judged as the
/// creature dies, not again as the ability resolves. "Your turn" is its controller's as it last was.
fn another_creature_dies_during_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if q.state().turn.active != me.controller {
        return None;
    }
    triggers::another_creature_dies(q, me.source, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_creature_dies_during_your_turn),
            effects::plus_one_counter_on_this,
            "Whenever another creature dies during your turn, put a +1/+1 counter on Vogar.",
        ),
        triggered(
            triggers::THIS_DIES,
            effects::draw_for_each_counter_on_this::<{ CounterKind::PlusOne as usize }>,
            "When Vogar dies, draw a card for each +1/+1 counter on it.",
        ),
    ],
    ..oracle::VOGAR_NECROPOLIS_TYRANT
};
