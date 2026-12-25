use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, create X 2/2 green Wolf creature tokens, where X is the number of your opponents with four
/// or more cards in hand." (CR 111.1, 608.2c): X counts the opponents still in the game as the ability resolves, each one's hand
/// as it is then - an opponent with three cards does not count, one with four does, and a larger hand is no more than one.
fn create_a_wolf_per_opponent_with_four_or_more_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.state().opponents(item.controller).filter(|&p| g.state().zone(Zone::hand(p)).len() >= 4).count();
    tokens::create(g, item.controller, &tokens::WOLF, x as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        create_a_wolf_per_opponent_with_four_or_more_cards,
        "At the beginning of your upkeep, create X 2/2 green Wolf creature tokens, where X is the number of your opponents with four or more cards in hand.",
    )],
    ..oracle::WOLFCALLERS_HOWL
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
