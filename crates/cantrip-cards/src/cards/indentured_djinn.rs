use cantrip_api::*;
use cantrip_mechanics::{effects, players, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Each other player may draw up to three cards" (CR 101.4, 121.2c): each other player in turn order chooses how many, knowing
/// what those before them chose, and then they draw in that order.
fn each_other_player_may_draw_up_to_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut draws = Vec::new();
    players::each_in_turn(g, &others, |g, player| {
        draws.push((player, effects::how_many_to_draw_up_to(g, player, item.object, 3)?));
        Ok(())
    })?;
    for (player, n) in draws {
        g.draw(player, n);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, each_other_player_may_draw_up_to_three, "When this creature enters, each other player may draw up to three cards.")],
    ..oracle::INDENTURED_DJINN
};
