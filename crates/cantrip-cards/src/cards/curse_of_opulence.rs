use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a Gold token. Each opponent attacking that player does the same." The players who do it are read as the ability
/// resolves (CR 506.2), by `effects::controller_and_each_opponent_attacking_enchanted_player`.
fn gold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let makers = effects::controller_and_each_opponent_attacking_enchanted_player(g, item);
    if makers.is_empty() {
        return Ok(());
    }
    let token = g.card_id(&tokens::GOLD);
    let tokens: Vec<(CardId, PlayerId)> = makers.into_iter().map(|p| (token, p)).collect();
    g.create_tokens_together(&tokens)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(cantrip_mechanics::triggers::ENCHANTED_PLAYER_ATTACKED, gold, "Whenever enchanted player is attacked, create a Gold token. Each opponent attacking that player does the same.")
        .once_per_batch()],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_OPULENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOLD];
