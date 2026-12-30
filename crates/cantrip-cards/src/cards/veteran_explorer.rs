use cantrip_api::*;
use cantrip_mechanics::lands::each_may_search_basic_lands_together;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "When this creature dies, each player may search their library for up to two basic land cards, put them onto the battlefield,
/// then shuffle" (CR 701.23, 101.4): every player in turn order from the active player searches for up to two basic lands or
/// chooses not to, before the next does, and then those who searched shuffle in turn order (the ruling of 2008-04-01). The lands found
/// enter together. Every player in the game is a searcher with a count of two.
fn each_player_may_search_for_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let searchers: Vec<(PlayerId, u32)> = g.state().apnap().map(|player| (player, 2)).collect();
    each_may_search_basic_lands_together(g, &searchers, item.object, false)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        each_player_may_search_for_two,
        "When this creature dies, each player may search their library for up to two basic land cards, put them onto the battlefield, then shuffle.",
    )],
    ..oracle::VETERAN_EXPLORER
};
