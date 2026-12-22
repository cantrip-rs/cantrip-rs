use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, effects, players, triggers::{THIS_ENTERS, YOUR_UPKEEP}};
use cantrip_oracle as oracle;

const DISCARD: Question = Question::new("DiscardInsteadOfLosingLife", "discard a card instead of losing 3 life?", "Otherwise you lose 3 life", "Discard a card", "Lose 3 life");
const DISCARD_TWO: Question = Question::new("DiscardTwoInsteadOfLosingLife", "discard two cards instead of losing 6 life?", "Otherwise you lose 6 life", "Discard two cards", "Lose 6 life");

/// One opponent's part of "each opponent loses 6 life unless they discard two cards" (CR 608.2d, 701.9, 119.3): they choose whether to
/// discard two, and then which. A player with fewer than two cards cannot, so they lose the life; so does a player the controller may
/// not cause to discard. The choice goes into `chosen`, for the discards and the life losses to happen together (CR 101.4).
fn discard_two_or_lose_six(g: &mut dyn Game, you: PlayerId, opponent: PlayerId, source: ObjectId, chosen: &mut Vec<Together>) -> Result<(), Suspend> {
    if g.state().zone(Zone::hand(opponent)).len() < 2
        || !may_cause(&*g, you, opponent, CauseKind::Discard)
        || !effects::ask_may(g, opponent, source, Purpose::Ask(&DISCARD_TWO))?
    {
        chosen.push(Together::Life { player: opponent, amount: -6 });
    } else {
        chosen.extend(choose_from_hand(g, opponent, source, 2)?.into_iter().map(|card| Together::Discard { card }));
    }
    Ok(())
}

/// "At the beginning of your upkeep, each opponent loses 3 life unless they discard a card. If you're the monarch, instead each opponent
/// loses 6 life unless they discard two cards." Each opponent in turn order (CR 101.4) makes their choice, then the discards and the life
/// losses happen together (`Game::together`). "If you're the monarch" is an effect's condition read as the ability resolves (CR 608.2c),
/// not an intervening "if", so it is read once, here, for the whole effect.
fn each_opponent_discards_or_loses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let monarch = g.state().player(you).monarch;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        if monarch {
            discard_two_or_lose_six(g, you, opponent, item.object, &mut chosen)
        } else {
            effects::choose_to_discard_a_card_or_lose_life(g, you, opponent, item.object, &DISCARD, 3, &mut chosen)
        }
    })?;
    g.together(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this enchantment enters, you become the monarch."),
        triggered(YOUR_UPKEEP, each_opponent_discards_or_loses, "At the beginning of your upkeep, each opponent loses 3 life unless they discard a card. If you're the monarch, instead each opponent loses 6 life unless they discard two cards."),
    ],
    ..oracle::COURT_OF_AMBITION
};
