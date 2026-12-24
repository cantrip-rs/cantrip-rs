use cantrip_api::*;
use cantrip_mechanics::{effects, hand, select::{self, part}, top_of_library};
use cantrip_oracle as oracle;

/// I: "you may reveal the top card of your library" is the controller's choice (CR 608.2d); revealing it does not move it.
const MAY_REVEAL: Question = Question::new(
    "Reveal",
    "reveal the top card of your library?",
    "The card is revealed, and put into your hand if it is a planeswalker card",
    "Reveal it",
    "Don't reveal it",
);

/// "A planeswalker card with mana value 6 or less", each card's own (CR 109.3).
fn planeswalker_card_of_mana_value_6_or_less(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Planeswalker) && q.mana_value(card) <= 6)
}

/// I: "Scry 4, then you may reveal the top card of your library. If a planeswalker card is revealed this way, put it into your
/// hand." (CR 701.22, 701.20a): the scry is done in full first, so the card revealed is the one it left on top. Nothing else
/// moves: a revealed card that is not a planeswalker card stays on top of the library.
fn scry_four_then_reveal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 4)?;
    g.end_sentence();
    let player = item.controller;
    let Some(&top) = top_of_library(g, player, 1).first() else { return Ok(()) };
    if !effects::ask_may(g, player, item.object, Purpose::Ask(&MAY_REVEAL))? {
        return Ok(());
    }
    g.reveal(player, &[top]);
    if g.chars(top).is(CardType::Planeswalker) {
        g.return_to_hand_revealed(&[top]);
    }
    Ok(())
}

/// II: "You may put a planeswalker card with mana value 6 or less from your hand onto the battlefield." (CR 608.2d): the
/// one card chosen from the whole hand, none when there is no such card or the controller declines.
fn put_planeswalker_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1))
        .with(part(&(planeswalker_card_of_mana_value_6_or_less as SelectFn), 0, ""))
        .called("planeswalker card with mana value 6 or less");
    hand::may_put_up_to_onto_battlefield(g, item.controller, item.object, rule)?;
    Ok(())
}

/// III: "You may activate the loyalty abilities of planeswalkers you control twice this turn rather than only once." (CR 606.3): a
/// rule about the player for the rest of the turn, so it reaches a planeswalker that arrives after this resolves too, and two
/// of these Sagas allow no third activation: each says "twice", not "one more time" (ruling 2022-09-09).
fn activate_loyalty_abilities_twice_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::LoyaltyTwice, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, scry_four_then_reveal, "I \u{2014} Scry 4, then you may reveal the top card of your library. If a planeswalker card is revealed this way, put it into your hand."),
        chapter(2, put_planeswalker_onto_battlefield, "II \u{2014} You may put a planeswalker card with mana value 6 or less from your hand onto the battlefield."),
        chapter(3, activate_loyalty_abilities_twice_this_turn, "III \u{2014} You may activate the loyalty abilities of planeswalkers you control twice this turn rather than only once."),
    ],
    ..oracle::URZA_ASSEMBLES_THE_TITANS
};
