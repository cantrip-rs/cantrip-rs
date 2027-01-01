use cantrip_api::*;
use cantrip_mechanics::vote;
use cantrip_oracle as oracle;

/// "Each opponent who voted for a choice you didn't vote for loses 2 life." (CR 119.3, 101.4): of the vote that triggered
/// this, all at once. An opponent with several votes loses 2 once (the ruling of 2014-05-29), also when another of their votes
/// was for a choice you voted for (the ruling of 2023-06-16 on Erestor of the Council, which has these words).
fn lose_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let losses: Vec<(PlayerId, i32)> = vote::opponents_voting_otherwise(g, item).into_iter().map(|player| (player, 2)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        vote::PLAYERS_FINISH_VOTING,
        lose_two,
        "Whenever players finish voting, each opponent who voted for a choice you didn't vote for loses 2 life.",
    )],
    ..oracle::GRUDGE_KEEPER
};
