use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Each player other than target player creates a 5/5 red Dragon creature token with flying." (CR 111.1, 608.2b): one token for
/// each player but the target, all created at once (CR 101.4). With its target gone the spell does nothing.
fn each_other_player_creates_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::player(g, item, 0) else {
        return Ok(());
    };
    let dragon = g.card_id(&tokens::DRAGON_5_5);
    let tokens: Vec<(CardId, PlayerId)> = g.state().apnap().filter(|&p| p != target).map(|p| (dragon, p)).collect();
    g.create_tokens_together(&tokens)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], each_other_player_creates_a_dragon), ..oracle::DEATH_BY_DRAGONS };

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_5_5];
