use cantrip_api::*;
use cantrip_mechanics::{affinity, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top five cards of your library. You may cast an artifact spell from among them this turn. If you do, it has affinity for
/// artifacts." (CR 601.3, 702.41a): the cards are exiled together, and any of them may be cast as an artifact spell, for its costs and at
/// its usual time, until one has been (`PlayGrant::among`).
fn exile_the_top_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let top = top_of_library(g, item.controller, 5);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    let Some(&first) = exiled.first() else { return Ok(()) };
    let terms = PlayGrant { spells: SpellsAllowed::Artifact, affinity_for_artifacts: true, ..PlayGrant::CAST };
    let grant = PlayGrant { expiry: Expiry::EndOfTurn, among: Some(Among::one(first)), ..terms };
    for card in exiled {
        g.allow_play(card, item.controller, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        exile_the_top_five,
        "Whenever Chiss-Goria attacks, exile the top five cards of your library. You may cast an artifact spell from among them this turn. If you do, it has affinity for artifacts.",
    )],
    ..oracle::CHISS_GORIA_FORGE_TYRANT
};
