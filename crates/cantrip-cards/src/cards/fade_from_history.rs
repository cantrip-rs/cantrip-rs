use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// An artifact or an enchantment.
fn artifact_or_enchantment(g: &dyn Game, id: ObjectId) -> bool {
    let chars = g.chars(id);
    chars.is(CardType::Artifact) || chars.is(CardType::Enchantment)
}

/// "Each player who controls an artifact or enchantment creates a 2/2 green Bear creature token. Then destroy all artifacts and
/// enchantments." (CR 111.1, 101.4, 701.8a): the players are judged before any token is made, the tokens are made together, and
/// every artifact and enchantment is destroyed at once.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let bear = g.card_id(&tokens::BEAR);
    let tokens: Vec<(CardId, PlayerId)> = players
        .into_iter()
        .filter(|&p| g.permanents_of(p).into_iter().any(|id| artifact_or_enchantment(g, id)))
        .map(|p| (bear, p))
        .collect();
    g.create_tokens_together(&tokens)?;
    g.end_sentence();
    let doomed: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| artifact_or_enchantment(g, id)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FADE_FROM_HISTORY };

pub static EXTRA: &[&CardDef] = &[&tokens::BEAR];
