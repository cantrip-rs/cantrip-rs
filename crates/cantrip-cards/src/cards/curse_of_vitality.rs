use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted player is attacked, you gain 2 life. Each opponent attacking that player does the same." (CR 506.2,
/// 119.3): each player the helper names, as the ability resolves, gains 2 life.
fn gain_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for p in effects::controller_and_each_opponent_attacking_enchanted_player(g, item) {
        g.gain_life(p, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYER_ATTACKED,
        gain_two_life,
        "Whenever enchanted player is attacked, you gain 2 life. Each opponent attacking that player does the same.",
    )
    .once_per_batch()],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_VITALITY
};
