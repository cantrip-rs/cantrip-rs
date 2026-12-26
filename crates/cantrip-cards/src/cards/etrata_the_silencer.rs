use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile target creature that player controls and put a hit counter on that card. That player loses the game if they own three or
/// more exiled cards with hit counters on them. Etrata's owner shuffles Etrata into their library" (CR 122.1, 104.3e, 701.24c). A
/// token is no card (CR 111.1), so it is not counted. The counters count whatever put them there. With its target illegal the whole
/// ability does nothing (CR 608.2b).
fn exile_and_mark(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Target::Player(player)) = (targets::object(g, item, 0), item.subject) else { return Ok(()) };
    let exiled = g.exile_all(&[creature]);
    effects::counters_on_each(g, &exiled, CounterKind::Hit, 1);
    g.end_sentence();
    let hits = g.state().zone(Zone::exile(player)).iter().filter(|&&card| !g.obj(card).token && g.obj(card).counters(CounterKind::Hit) > 0).count();
    if hits >= 3 {
        g.lose_game(player);
    }
    g.end_sentence();
    effects::shuffle_this_into_its_owners_library(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        exile_and_mark,
        "Whenever Etrata deals combat damage to a player, exile target creature that player controls and put a hit counter on that card. That player loses the game if they own three or more exiled cards with hit counters on them. Etrata's owner shuffles Etrata into their library.",
    )
    .targets(&[target(targets::creature_that_player_controls)])],
    ..oracle::ETRATA_THE_SILENCER
};
