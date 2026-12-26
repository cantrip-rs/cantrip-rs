use cantrip_api::*;
use cantrip_mechanics::{choose, fading, select, triggers};
use cantrip_oracle as oracle;

/// Fading 4 (CR 702.32a): the upkeep step removes a fade counter, and sacrifices the artifact when none is left. The
/// second ability is "At the beginning of each player's upkeep, that player taps an untapped artifact, creature, or land
/// they control for each fade counter on this artifact" (CR 503.1a, 701.26a). The player whose upkeep it is chooses which
/// permanents to tap, unless there are no more eligible permanents than counters, in which case all of them are tapped
/// (CR 101.4).
pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<4>),
    abilities: &[
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Tangle Wire. If you can't, sacrifice it."),
        triggered(
            triggers::EACH_PLAYERS_UPKEEP,
            tap_for_each_fade_counter,
            "At the beginning of each player's upkeep, that player taps an untapped artifact, creature, or land they control for each fade counter on this artifact.",
        ),
    ],
    ..oracle::TANGLE_WIRE
};

fn tap_for_each_fade_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let count = g.obj(item.object).counters(CounterKind::Fade).max(0) as u32;
    if count == 0 {
        return Ok(());
    }
    let eligible: Vec<ObjectId> = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| {
            !g.obj(id).tapped && (g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Land))
        })
        .collect();
    if eligible.is_empty() {
        return Ok(());
    }
    let chosen = if eligible.len() as u32 <= count {
        eligible
    } else {
        choose::select(g, player, item.object, Purpose::Tap, eligible, select::cards(select::exactly(count)))?
    };
    g.tap_together(&chosen);
    Ok(())
}
