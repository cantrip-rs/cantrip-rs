use cantrip_api::*;
use cantrip_mechanics::hideaway;
use cantrip_mechanics::hideaway_play::play_exiled_card;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::{MULTICOLORED_SPELL_YOU_CAST, THIS_ENTERS};
use cantrip_oracle as oracle;

const PAY_FIVE_COLORS: Question = Question::new("PayFiveColors", "pay {cost} to play the exiled card without paying its mana cost?", "", "Pay {cost}", "Don't pay");

fn hide_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hideaway(g, item, 5)
}

/// "Whenever you cast a multicolored spell, create a Treasure token. Then you may pay {W}{U}{B}{R}{G}. If you do, you may play the
/// exiled card without paying its mana cost" (CR 111.1, 118.12, 608.2c, 118.9). The Treasure is made first, so it can pay part of
/// the cost (the card's rulings); the exiled card is played only if the payment was made.
fn treasure_then_pay_to_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    tokens::create_treasure(g, you)?;
    if g.may_pay(g.item_asker(item, you), item.object, cost("{W}{U}{B}{R}{G}"), &PAY_FIVE_COLORS)? {
        play_exiled_card(g, item, you)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, hide_a_card, "Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)"),
        triggered(
            MULTICOLORED_SPELL_YOU_CAST,
            treasure_then_pay_to_play,
            "Whenever you cast a multicolored spell, create a Treasure token. Then you may pay {W}{U}{B}{R}{G}. If you do, you may play the exiled card without paying its mana cost.",
        ),
    ],
    ..oracle::WIDESPREAD_THIEVING
};
