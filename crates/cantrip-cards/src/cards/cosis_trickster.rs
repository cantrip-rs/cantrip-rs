use cantrip_api::*;
use cantrip_mechanics::effects::may_put_a_counter_on_this;
use cantrip_oracle as oracle;

/// "Whenever an opponent shuffles their library" (CR 701.24a, 603.2): once for each shuffle,
/// whatever told them to shuffle.
fn an_opponent_shuffles(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Shuffled { player, .. } if *player != me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "You may put a +1/+1 counter on this creature" (CR 603.2, 122.1): the "may" is asked as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SHUFFLED, an_opponent_shuffles),
        may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "Whenever an opponent shuffles their library, you may put a +1/+1 counter on this creature.",
    )],
    ..oracle::COSIS_TRICKSTER
};
