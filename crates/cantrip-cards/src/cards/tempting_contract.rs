use cantrip_api::*;
use cantrip_mechanics::{effects, tempting_offer, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each opponent may create a Treasure token."
const OFFER: Question = Question::new("CreateTreasure", "create a Treasure token?", "You create one, and so does the player who asks", "Create a Treasure", "No Treasure");

/// "Each opponent may create a Treasure token. For each opponent who does, you create a Treasure token." The opponents answer in
/// turn order, each knowing the answers before theirs, and those who accepted create their tokens together (CR 101.4, 608.2e);
/// the controller then creates one for each of them.
fn offer_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let accepted = tempting_offer::accepting_opponents(g, item.controller, |g, opponent| effects::ask_may(g, opponent, item.object, Purpose::Ask(&OFFER)))?;
    let theirs: Vec<Together> = accepted.iter().map(|&player| Together::CreateTokens { token: &tokens::TREASURE, player, count: 1 }).collect();
    g.together(&theirs);
    if !accepted.is_empty() {
        tokens::create_by_rule(g, item.controller, &tokens::TREASURE, accepted.len() as u32, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, offer_treasures, "At the beginning of your upkeep, each opponent may create a Treasure token. For each opponent who does, you create a Treasure token.")],
    ..oracle::TEMPTING_CONTRACT
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
