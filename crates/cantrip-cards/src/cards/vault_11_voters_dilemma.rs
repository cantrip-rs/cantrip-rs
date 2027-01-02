use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, vote};
use cantrip_oracle as oracle;

/// "For each opponent, you create a 1/1 white Human Soldier creature token" (CR 111.1): all at once.
fn a_human_soldier_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, opponents)?;
    Ok(())
}

/// "Each player secretly votes for up to one creature, then those votes are revealed. If no creature got votes, each player draws a card.
/// Otherwise, destroy each creature with the most votes or tied for most votes." (CR 701.38a, 101.4, 701.8a): those are destroyed together.
fn secret_vote_for_up_to_one_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let votes = vote::secretly_for_up_to_one_permanent(g, item, &creatures, "creature")?;
    let most = vote::most_votes(&creatures, &votes);
    if most.is_empty() {
        effects::each_player_draws::<1>(g, item)?;
    } else {
        g.destroy_all(&most);
    }
    Ok(())
}

const VOTE: &str = "II, III \u{2014} Each player secretly votes for up to one creature, then those votes are revealed. If no creature got votes, each player draws a card. Otherwise, destroy each creature with the most votes or tied for most votes.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, a_human_soldier_for_each_opponent, "I \u{2014} For each opponent, you create a 1/1 white Human Soldier creature token."),
        chapter(2, secret_vote_for_up_to_one_creature, VOTE),
        chapter(3, secret_vote_for_up_to_one_creature, VOTE),
    ],
    ..oracle::VAULT_11_VOTERS_DILEMMA
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
