use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, tokens, triggers};
use cantrip_oracle as oracle;

const MONEY: u8 = 0;
const FRIENDS: u8 = 1;
const SECRETS: u8 = 2;

/// "Each opponent chooses money, friends, or secrets", in turn order and in the open (CR 101.4), then a sentence for each word (CR
/// 608.2c): you do your part once for every player who chose it.
fn each_opponent_chooses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| g.state().opponents(you).any(|opponent| opponent == player)).collect();
    let mut chosen: Vec<(PlayerId, u8)> = Vec::new();
    players::each_in_turn(g, &opponents, |g, player| {
        chosen.push((player, choose::option(g, player, item.object, item.ability.card, MONEY..SECRETS + 1)?));
        Ok(())
    })?;
    let who_chose = |g: &dyn Game, word: u8| -> Vec<PlayerId> {
        chosen.iter().filter(|&&(player, choice)| choice == word && g.state().opponents(you).any(|opponent| opponent == player)).map(|&(player, _)| player).collect()
    };
    g.end_sentence();
    let money = who_chose(g, MONEY);
    tokens::you_and_each_create(g, &tokens::TREASURE, you, &money)?;
    g.end_sentence();
    let friends = who_chose(g, FRIENDS);
    tokens::you_and_each_create(g, &tokens::CITIZEN, you, &friends)?;
    g.end_sentence();
    for player in who_chose(g, SECRETS) {
        effects::you_and_player_each_draw(g, you, player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["Money", "Friends", "Secrets"],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        each_opponent_chooses,
        "At the beginning of your upkeep, each opponent chooses money, friends, or secrets. For each player who chose money, you and that player each create a Treasure token. For each player who chose friends, you and that player each create a 1/1 green and white Citizen creature token. For each player who chose secrets, you and that player each draw a card.",
    )],
    ..oracle::MASTER_OF_CEREMONIES
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &tokens::CITIZEN];
