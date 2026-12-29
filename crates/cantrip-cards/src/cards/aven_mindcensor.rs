use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If an opponent would search a library, that player searches the top four cards of that library instead." (CR 701.23f): any
/// player's library, whatever has the opponent search it.
fn opponents_search_the_top_four(_: &dyn Query, asker: &Asker, searcher: PlayerId, _: PlayerId) -> Option<u32> {
    (searcher != asker.controller).then_some(4)
}

pub static CARD: CardDef = CardDef {
    search_portions: &[opponents_search_the_top_four],
    ..oracle::AVEN_MINDCENSOR
};
