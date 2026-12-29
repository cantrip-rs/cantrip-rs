use cantrip_api::*;
use cantrip_mechanics::{library, suspend, triggers};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile a nonland card. Put two time counters on that card. If it doesn't
/// have suspend, it gains suspend." (CR 701.13a, 122.1, 702.62a): the lands exiled on the way stay in exile.
fn exile_until_a_nonland_and_suspend_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = library::exile_until_any_nonland(g, item.controller, None) else { return Ok(()) };
    g.end_sentence();
    g.add_counters(card, CounterKind::Time, 2);
    g.end_sentence();
    suspend::gains_suspend_if_it_lacks_it(g, item.object, card);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        exile_until_a_nonland_and_suspend_it,
        "Whenever Kang Prime enters or attacks, exile cards from the top of your library until you exile a nonland card. Put two time counters on that card. If it doesn't have suspend, it gains suspend.",
    )],
    ..oracle::KANG_PRIME
};
