use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Each player draws a card. If you have the city's blessing, instead only you draw a card." (CR 702.131c, 608.2c, 101.4):
/// no intervening "if", so the blessing is asked as this resolves (the ruling). The players draw in turn order.
fn each_player_or_only_you_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.state().player(item.controller).citys_blessing {
        g.draw(item.controller, 1);
        return Ok(());
    }
    effects::each_player_draws_a_card(g, item)
}

/// "Ascend" on a permanent (CR 702.131b): the rules give the city's blessing the moment there are ten permanents.
pub static CARD: CardDef = CardDef {
    ascend: true,
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        each_player_or_only_you_draw,
        "At the beginning of your upkeep, each player draws a card. If you have the city's blessing, instead only you draw a card.",
    )],
    ..oracle::KUMENAS_AWAKENING
};
