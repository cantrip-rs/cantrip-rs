use cantrip_api::*;
use cantrip_mechanics::lands::each_may_search_basic_lands_together;
use cantrip_oracle as oracle;

/// "Destroy all nonbasic lands. For each land destroyed this way, its controller may search their library for a basic land card
/// and put it onto the battlefield. Then each player who searched their library this way shuffles." (CR 701.8a, 608.2c, 101.4):
/// the lands are destroyed at once; each land's controller is read before that (CR 608.2h), and only a land destroyed counts, so
/// an indestructible one gives no search. A player with several gets as many cards from the one search (CR 701.23h), the players
/// in turn order, and the lands found enter together.
fn destroy_then_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonbasic: Vec<(ObjectId, PlayerId)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Land) && !g.chars(id).supertypes.basic)
        .map(|id| (id, g.controller(id)))
        .collect();
    let lands: Vec<ObjectId> = nonbasic.iter().map(|&(id, _)| id).collect();
    let destroyed = g.destroy_all(&lands);
    g.end_sentence();
    let searchers: Vec<(PlayerId, u32)> = nonbasic.iter().filter(|&&(land, _)| destroyed.permanents().contains(&land)).map(|&(_, player)| (player, 1)).collect();
    each_may_search_basic_lands_together(g, &searchers, item.object, false)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_then_search), ..oracle::FROM_THE_ASHES };
