use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 black Minion creature token (CR 111.4). Infernal Genesis makes it.
pub static MINION: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Minion)
};

/// "That player mills a card. Then they create X 1/1 black Minion creature tokens, where X is the milled card's mana value"
/// (CR 701.17a, 111.1): the player whose upkeep began mills one card, and that player makes the tokens. Nothing milled, or a card
/// with no mana cost, makes none (CR 202.3; 2008-08-01 ruling). A split card's mana value is both halves together, which
/// `Game::mana_value` already gives.
fn that_player_mills_and_makes_minions(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else {
        return Ok(());
    };
    let milled = g.mill_result(player, 1).milled;
    let x: u32 = milled.into_iter().map(|card| g.mana_value(card)).sum();
    g.end_sentence();
    tokens::create(g, player, &MINION, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        that_player_mills_and_makes_minions,
        "At the beginning of each player's upkeep, that player mills a card. Then they create X 1/1 black Minion creature tokens, where X is the milled card's mana value.",
    )],
    ..oracle::INFERNAL_GENESIS
};

pub static EXTRA: &[&CardDef] = &[&MINION];
