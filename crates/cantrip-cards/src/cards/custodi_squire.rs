use cantrip_api::*;
use cantrip_mechanics::{triggers, vote};
use cantrip_oracle as oracle;

/// "Starting with you, each player votes for an artifact, creature, or enchantment card in your graveyard. Return each card with
/// the most votes or tied for most votes to your hand" (CR 701.38a): the cards there as the ability resolves; with none there
/// is nothing to vote for and nothing returns.
fn vote_to_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let candidates: Vec<ObjectId> = g
        .state()
        .zone(Zone::graveyard(you))
        .iter()
        .copied()
        .filter(|&card| {
            let chars = g.chars(card);
            chars.is(CardType::Artifact) || chars.is(CardType::Creature) || chars.is(CardType::Enchantment)
        })
        .collect();
    if candidates.is_empty() {
        return Ok(());
    }
    let votes = vote::for_permanents(g, item.object, you, &candidates)?;
    g.return_to_hand(&vote::most_votes(&candidates, &votes));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, vote_to_return, "Will of the council — When this creature enters, starting with you, each player votes for an artifact, creature, or enchantment card in your graveyard. Return each card with the most votes or tied for most votes to your hand.")],
    ..oracle::CUSTODI_SQUIRE
};
