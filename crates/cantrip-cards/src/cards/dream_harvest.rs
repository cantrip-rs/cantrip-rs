use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Each opponent exiles cards from the top of their library until they have exiled cards with total mana value 5 or
/// greater this way. Until end of turn, you may cast cards exiled this way without paying their mana costs" (CR 608.2c,
/// 118.9): each opponent in turn order exiles theirs (`library::exile_until_total_mana_value`). You may cast any of them, from
/// any opponent, for free until the cleanup step (CR 514.2); a land among them cannot be cast.
fn exile_and_cast_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let mut exiled = Vec::new();
    for opponent in opponents {
        exiled.extend(library::exile_until_total_mana_value(g, opponent, 5));
    }
    let grant = PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    for card in exiled {
        g.allow_play(card, item.controller, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_and_cast_free),
    ..oracle::DREAM_HARVEST
};
