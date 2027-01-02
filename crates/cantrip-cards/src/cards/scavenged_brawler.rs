use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put four +1/+1 counters, a flying counter, a vigilance counter, a trample counter, and a lifelink counter on that creature" (CR 122.1):
/// nothing if the target is no longer legal (CR 608.2b).
fn put_its_counters_on_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters_together(&[
        (creature, CounterKind::PlusOne, 4),
        (creature, CounterKind::Flying, 1),
        (creature, CounterKind::Vigilance, 1),
        (creature, CounterKind::Trample, 1),
        (creature, CounterKind::Lifelink, 1),
    ]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // The ability is an ordinary activated ability of the card in the graveyard (CR 113.6).
    abilities: &[ability(cost("{5}").and(EXILE_THIS), put_its_counters_on_target_creature, "{5}, Exile this card from your graveyard: Choose target creature. Put four +1/+1 counters, a flying counter, a vigilance counter, a trample counter, and a lifelink counter on that creature. Activate only as a sorcery.")
        .from(ZoneKind::Graveyard)
        .sorcery_speed()
        .targets(&[targets::CREATURE])],
    ..oracle::SCAVENGED_BRAWLER
};
