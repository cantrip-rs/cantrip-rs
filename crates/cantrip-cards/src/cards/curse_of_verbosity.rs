use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted player is attacked, you draw a card. Each opponent attacking that player does the same." (CR 506.2,
/// 121.1): each player the helper names, as the ability resolves, draws one card.
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for p in effects::controller_and_each_opponent_attacking_enchanted_player(g, item) {
        g.draw(p, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYER_ATTACKED,
        draw_a_card,
        "Whenever enchanted player is attacked, you draw a card. Each opponent attacking that player does the same.",
    )
    .once_per_batch()],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_VERBOSITY
};
