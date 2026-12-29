use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a land enters during your turn" (CR 603.6a, 603.2): any player's land, while this ability's controller is the active
/// player. Whose turn it is belongs to the event, so nothing asks it again as the ability resolves.
fn a_land_enters_during_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if q.state().turn.active != me.controller {
        return None;
    }
    triggers::a_land_enters(q, me, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_land_enters_during_your_turn),
        effects::plus_one_counter_on_this,
        "Whenever a land enters during your turn, put a +1/+1 counter on this creature.",
    )],
    ..oracle::FOE_LIAGE
};
