use cantrip_api::*;
use cantrip_mechanics::{library, suspend, time_travel::time_travel_times, triggers};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile a nonland card. Put three time counters on it. If it doesn't have
/// suspend, it gains suspend." (CR 701.13a, 122.1, 702.62a): the lands exiled on the way stay in exile.
fn allons_y(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = library::exile_until_any_nonland(g, item.controller, None) else { return Ok(()) };
    g.end_sentence();
    g.add_counters(card, CounterKind::Time, 3);
    g.end_sentence();
    suspend::gains_suspend_if_it_lacks_it(g, item.object, card);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_ATTACK,
            allons_y,
            "Allons-y! \u{2014} Whenever you attack, exile cards from the top of your library until you exile a nonland card. Put three time counters on it. If it doesn't have suspend, it gains suspend.",
        ),
        ability(cost("{7}"), time_travel_times::<3>, "Timey-Wimey \u{2014} {7}: Time travel three times. Activate only as a sorcery.").sorcery_speed(),
    ],
    ..oracle::THE_TENTH_DOCTOR
};
