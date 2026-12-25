use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted player is attacked, create a 2/2 black Zombie creature token. Each opponent attacking that player does
/// the same." (CR 506.2, 111.1): each player the helper names, as the ability resolves, gets one Zombie, together (CR 101.4).
fn create_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let makers = effects::controller_and_each_opponent_attacking_enchanted_player(g, item);
    if makers.is_empty() {
        return Ok(());
    }
    let zombie = g.card_id(&tokens::ZOMBIE);
    let tokens: Vec<(CardId, PlayerId)> = makers.into_iter().map(|p| (zombie, p)).collect();
    g.create_tokens_together(&tokens)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYER_ATTACKED,
        create_zombie,
        "Whenever enchanted player is attacked, create a 2/2 black Zombie creature token. Each opponent attacking that player does the same.",
    )
    .once_per_batch()],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_DISTURBANCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
