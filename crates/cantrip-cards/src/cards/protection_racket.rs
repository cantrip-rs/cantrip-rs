use cantrip_api::*;
use cantrip_mechanics::{players::reached, top_of_library, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

const QUESTION: Question = Question::new(
    "PayLifeToExileIt",
    "pay {cost}?",
    "If you do, that card is exiled; otherwise it's put into its owner's hand",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "Repeat the following process for each opponent in turn order. Reveal the top card of your library. That player may pay life
/// equal to that card's mana value. If they do, exile that card. Otherwise, put it into your hand." Each time a new top card is
/// revealed. An opponent who left the game on the way is passed over (CR 800.4a), one without enough life can't pay (CR
/// 119.4), and with an empty library nothing is revealed or asked.
fn repeat_reveal_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    for opponent in opponents {
        if !reached(g, opponent) {
            continue;
        }
        let Some(&card) = top_of_library(g, you, 1).first() else { continue };
        g.reveal(you, &[card]);
        let mana_value = g.mana_value(card);
        if g.may_pay(g.item_asker(item, opponent), card, Cost::pay_life(mana_value), &QUESTION)? {
            g.exile(card);
        } else {
            g.return_to_hand_revealed(&[card]);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        repeat_reveal_for_each_opponent,
        "At the beginning of your upkeep, repeat the following process for each opponent in turn order. Reveal the top card of your library. That player may pay life equal to that card's mana value. If they do, exile that card. Otherwise, put it into your hand.",
    )],
    ..oracle::PROTECTION_RACKET
};
