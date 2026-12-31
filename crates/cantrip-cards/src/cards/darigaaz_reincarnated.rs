use cantrip_api::*;
use cantrip_mechanics::{replacements, triggers};
use cantrip_oracle as oracle;

/// "Instead exile it with three egg counters on it" (CR 614.1a, 122.6): put there by whoever controlled it.
fn exiled_with_three_eggs(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    replacements::exile_instead_apply(q, asker, proposal);
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::Egg as usize] += 3;
    }
}

/// "If this card is exiled with an egg counter on it", asked as the ability triggers and again as it resolves (CR 603.4).
fn exiled_with_an_egg(q: &dyn Query, asker: &Asker) -> bool {
    is_live(q, asker.source) && q.obj(asker.source).zone.is(ZoneKind::Exile) && q.obj(asker.source).counters(CounterKind::Egg) > 0
}

/// "Remove an egg counter from it. Then if this card has no egg counters on it, return it to the battlefield" (CR 608.2c), under the
/// control of the player whose ability it is: its owner (CR 108.4a, 110.2a).
fn hatch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.remove_counters(item.object, CounterKind::Egg, 1);
    g.end_sentence();
    if g.obj(item.object).counters(CounterKind::Egg) == 0 {
        g.put_onto_battlefield(item.object, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        replacements::this_would_die,
        exiled_with_three_eggs,
        "exiles Darigaaz with three egg counters on it instead of letting it die",
    )],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        hatch,
        "At the beginning of your upkeep, if this card is exiled with an egg counter on it, remove an egg counter from it. Then if this card has no egg counters on it, return it to the battlefield.",
    )
    .condition(exiled_with_an_egg)
    .functions_in(ZoneKinds::of(&[ZoneKind::Exile]))],
    ..oracle::DARIGAAZ_REINCARNATED
};
