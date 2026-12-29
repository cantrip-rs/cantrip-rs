use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "{1}, {T}: Put a storage counter on this land." (CR 122.1).
fn put_a_storage_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Storage, 1);
    Ok(())
}

/// "{T}, Remove any number of storage counters from this land: Add {C} for each storage counter removed this way." (CR 605.1a):
/// any number, none too (CR 107.1c), and the mana is what was removed.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}, {T}"), put_a_storage_counter, "{1}, {T}: Put a storage counter on this land."),
        mana_ability(
            TAP.and(remove_any_number_of_counters(CounterKind::Storage)),
            add_by(lands::add_for_each_storage_counter_removed::<{ Mana::C as u8 }>),
            "{T}, Remove any number of storage counters from this land: Add {C} for each storage counter removed this way.",
        )
        .x_is_mana_amount(),
    ],
    ..oracle::MAGE_RING_NETWORK
};
