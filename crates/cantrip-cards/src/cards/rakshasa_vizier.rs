use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever one or more cards are put into exile from your graveyard" (CR 603.2c, 603.10a): each card that leaves the ability's
/// controller's graveyard for exile is its own event, and the card is the trigger's subject. A token in a graveyard is no card
/// (CR 108.2b) but stays there until it ceases to exist (CR 111.8), so it never makes such an event. The ability's
/// `.once_per_batch()` groups the cards that leave together, so one trigger counts them all.
fn cards_exiled_from_your_graveyard(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. } if *from == Zone::graveyard(me.controller) && to.is(ZoneKind::Exile) => {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Whenever one or more cards are put into exile from your graveyard, put that many +1/+1 counters on this creature" (CR 122.1,
/// 603.2c): one counter for each card that left together, wherever that card is by the time this resolves.
/// `effects::that_many_plus_one_counters_on_this` is the whole resolution.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, cards_exiled_from_your_graveyard),
        effects::that_many_plus_one_counters_on_this,
        "Whenever one or more cards are put into exile from your graveyard, put that many +1/+1 counters on this creature.",
    )
    .once_per_batch()],
    ..oracle::RAKSHASA_VIZIER
};
