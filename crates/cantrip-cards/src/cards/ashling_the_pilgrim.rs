use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on Ashling. If this is the third time this ability has resolved this turn, remove all +1/+1 counters from
/// Ashling, and it deals that much damage to each creature and each player" (CR 608.2c, 122.1). The resolutions of this instance of
/// the ability this turn count it (`History::resolutions`), each an ability of its own (CR 113.2c). The `Resolved` record of this
/// resolution is made only after its effect has run (CR 608.2n), so the count during it is the earlier resolutions: this one is
/// the third when two have come before. "That much" is the number of counters really removed: none from an Ashling that has left the
/// battlefield (the ruling).
fn put_a_counter_and_on_the_third_resolution_deal_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    if g.history().resolutions(item) + 1 == 3 {
        let all = g.obj(item.object).counters(CounterKind::PlusOne);
        let removed = g.remove_counters(item.object, CounterKind::PlusOne, all);
        effects::damage_each_creature_and_player_n(g, item, removed as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}"),
        put_a_counter_and_on_the_third_resolution_deal_that_many,
        "{1}{R}: Put a +1/+1 counter on Ashling. If this is the third time this ability has resolved this turn, remove all +1/+1 counters from Ashling, and it deals that much damage to each creature and each player.",
    )],
    ..oracle::ASHLING_THE_PILGRIM
};
