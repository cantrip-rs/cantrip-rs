use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "Whenever Thada Adel deals combat damage to a player, search that player's library for an artifact card and exile it. Then that
/// player shuffles. Until end of turn, you may play that card" (CR 701.23a, 608.2c, 611.2a). The controller finds the card and may
/// play it until the cleanup step (CR 514.2), a land among them included; an empty search grants nothing, and the shuffle still happens.
fn search_exile_and_may_play_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(that) = item.subject else { return Ok(()) };
    let found = library::search(g, item.controller, that, item.object, SearchDestination::Exile, select::ARTIFACT_CARD)?;
    // Exile gives each card a new object (CR 400.7): the play is granted to the ids exile returns, and only those in exile.
    for card in g.exile_all(&found) {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, item.controller, PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
        }
    }
    g.shuffle(that);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        search_exile_and_may_play_an_artifact,
        "Whenever Thada Adel deals combat damage to a player, search that player's library for an artifact card and exile it. Then that player shuffles. Until end of turn, you may play that card.",
    )],
    ..oracle::THADA_ADEL_ACQUISITOR
};
