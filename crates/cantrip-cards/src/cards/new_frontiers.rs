use cantrip_api::*;
use cantrip_mechanics::lands::each_may_search_basic_lands_together;
use cantrip_oracle as oracle;

/// "Each player may search their library for up to X basic land cards and put them onto the battlefield tapped. Then each player who
/// searched their library this way shuffles." (CR 107.3a, 101.4, 701.23): every player, asked in turn order, and the lands found
/// enter together before anyone who searched shuffles.
fn each_player_may_search_for_x_basic_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let searchers: Vec<(PlayerId, u32)> = g.state().apnap().map(|player| (player, u32::from(item.x))).collect();
    each_may_search_basic_lands_together(g, &searchers, item.object, true)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_player_may_search_for_x_basic_lands), ..oracle::NEW_FRONTIERS };
