use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If an opponent searched their library this turn" (CR 118.9, 701.23a): one opponent searched the library that is their own,
/// whatever told them to and whether or not they found anything; a search of another player's library is not one of theirs.
fn an_opponent_searched_their_library(q: &dyn Query, asker: &Asker) -> bool {
    q.history().select(EventQuery::kind(EventMask::SEARCHED).this_turn()).any(|r| {
        matches!(r.event, Event::Searched { player, library }
            if player == library && q.state().opponents_ever(asker.controller).any(|opponent| opponent == player))
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_player_mills::<13>),
    ways: &[way(cost("{0}"), ZoneKind::Hand, "Pay {0}").condition(an_opponent_searched_their_library)],
    ..oracle::ARCHIVE_TRAP
};
