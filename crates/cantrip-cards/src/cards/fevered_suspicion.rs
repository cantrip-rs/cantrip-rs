use cantrip_api::*;
use cantrip_mechanics::{choose, library};
use cantrip_oracle as oracle;

/// "Each opponent exiles cards from the top of their library until they exile a nonland card" (CR 701.13a, 101.4): in turn
/// order, each opponent's one nonland card is taken, the lands exiled with it left in exile.
fn exile_from_each_opponent_then_cast_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let mut hits = Vec::new();
    for opponent in opponents {
        let (_, hit) = library::exile_until_nonland(g, opponent, None, &|_, _| true);
        hits.extend(hit);
    }
    // "You may cast any number of spells from among those nonland cards without paying their mana costs" (CR 608.2g, 118.9).
    choose::cast_any_number_free(g, item.controller, item.object, &hits)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_from_each_opponent_then_cast_free),
    rebound: true,
    ..oracle::FEVERED_SUSPICION
};
