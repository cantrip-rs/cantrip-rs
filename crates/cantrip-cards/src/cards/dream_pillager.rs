use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Exile that many cards from the top of your library. Until end of turn, you may cast spells from among those exiled cards."
/// (CR 406.1, 601.3): "that many" is the damage dealt (`item.data[0]`). Only spells: a land among them can't be played (CR 305.9), and
/// each is cast at its usual time for its usual costs (the rulings).
fn exile_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    library::exile_top_may_play(g, you, item.data[0] as usize, you, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        exile_that_many,
        "Whenever this creature deals combat damage to a player, exile that many cards from the top of your library. Until end of turn, you may cast spells from among those exiled cards.",
    )],
    ..oracle::DREAM_PILLAGER
};
