use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever an opponent gains life" (CR 119.3, 603.2): one trigger for each time a player who is an opponent of the ability's
/// controller gains life, and none for a gain of 0. The trigger carries how much was gained, for "that many" (`data[0]`).
fn an_opponent_gains_life(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LifeChange { player, delta, .. } if *delta > 0 && q.state().opponents(me.controller).any(|p| p == *player) => {
            Some(Fired { subject: Target::None, data: [*delta as u32, 0] })
        }
        _ => None,
    }
}

/// "Whenever an opponent gains life, put that many +1/+1 counters on this creature." Trample is the oracle's keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::LIFE_CHANGE, an_opponent_gains_life),
        effects::that_many_counters_on_self::<{ CounterKind::PlusOne as usize }>,
        "Whenever an opponent gains life, put that many +1/+1 counters on this creature.",
    )],
    ..oracle::KAVU_PREDATOR
};
