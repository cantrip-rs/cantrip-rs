use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, vote};
use cantrip_oracle as oracle;

/// "Each opponent who voted for a choice you voted for creates a Treasure token. You scry X, where X is the number of opponents who
/// voted for a choice you didn't vote for. Draw a card." An opponent with several votes may be both kinds, and the card is
/// drawn however anyone voted (the rulings).
fn after_the_vote(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let treasure = g.card_id(&tokens::TREASURE);
    let theirs: Vec<(CardId, PlayerId)> = vote::opponents_with_your_vote(g, item).into_iter().map(|opponent| (treasure, opponent)).collect();
    g.create_tokens_together(&theirs)?;
    effects::scry(g, item, vote::opponents_with_another_vote(item) as usize)?;
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        vote::PLAYERS_FINISH_VOTING,
        after_the_vote,
        "Whenever players finish voting, each opponent who voted for a choice you voted for creates a Treasure token. You scry X, where X is the number of opponents who voted for a choice you didn't vote for. Draw a card.",
    )],
    ..oracle::ERESTOR_OF_THE_COUNCIL
};
