use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls becomes tapped" (CR 603.2e, 701.26a): by any means, attacking included.
fn a_creature_an_opponent_controls_becomes_tapped(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Tapped { permanent, .. }
            if q.state().opponents(me.controller).any(|p| p == q.controller(*permanent))
                && q.chars(*permanent).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TAPPED, a_creature_an_opponent_controls_becomes_tapped),
        effects::plus_one_counter_on_this,
        "Whenever a creature an opponent controls becomes tapped, put a +1/+1 counter on this creature.",
    )],
    ..oracle::GIDEONS_AVENGER
};
