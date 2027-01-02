use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "If it doesn't have an indestructible counter on it" (CR 603.4): an intervening "if", asked as it triggers and again as it
/// resolves.
fn no_indestructible_counter(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Indestructible) == 0
}

/// "Put an indestructible counter on it." (CR 122.1b, 702.12b): nothing for a Risona that has left the battlefield (CR 400.7).
fn put_an_indestructible_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Indestructible, 1);
    Ok(())
}

/// "Remove an indestructible counter from Risona." (CR 122.1, 704.5g): lethal damage marked on it then destroys it (the ruling).
fn remove_an_indestructible_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.remove_counters(item.object, CounterKind::Indestructible, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            put_an_indestructible_counter,
            "Whenever Risona deals combat damage to a player, if it doesn't have an indestructible counter on it, put an indestructible counter on it.",
        )
        .condition(no_indestructible_counter),
        triggered(
            triggers::YOU_ARE_DEALT_COMBAT_DAMAGE,
            remove_an_indestructible_counter,
            "Whenever combat damage is dealt to you, remove an indestructible counter from Risona.",
        ),
    ],
    ..oracle::RISONA_ASARI_COMMANDER
};
