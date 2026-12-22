use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If an opponent had three or more cards put into their graveyard from anywhere this turn, you may pay {0} rather than pay this
/// spell's mana cost" (CR 118.9): the cards, counted once each, that a move into an opponent's graveyard this turn
/// made, whether or not they are still there, from any zone. A token is not a card (CR 111.7), so it does not count.
fn three_cards_put_into_an_opponents_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents_ever(asker.controller).any(|opponent| {
        let put_there = q
            .history()
            .select(EventQuery::kind(EventMask::ZONE_CHANGE).to(ZoneKind::Graveyard).this_turn())
            .filter(|r| {
                matches!(r.event, Event::ZoneChange { new, to, .. }
                    if to == Zone::graveyard(opponent) && !q.obj(new).token)
            })
            .count();
        put_there >= 3
    })
}

/// "Exile target player's graveyard" (CR 406.2, 608.2b): every card in that player's graveyard at resolution.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::exile_first_target_players_graveyard),
    ways: &[way(cost("{0}"), ZoneKind::Hand, "Pay {0}").condition(three_cards_put_into_an_opponents_graveyard)],
    ..oracle::RAVENOUS_TRAP
};
