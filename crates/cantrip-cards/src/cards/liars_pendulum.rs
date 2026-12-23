use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// The opponent's guess: whether a card with the chosen name is in the hand.
const GUESS: Question = Question::new("GuessCardInHand", "guess that a card with the chosen name is in that player's hand?", "", "It is in hand", "It isn't in hand");
const REVEAL: Question = Question::new("RevealHand", "reveal your hand?", "If your opponent guessed wrong, you draw a card", "Reveal", "Don't reveal");

/// "Choose a card name. Target opponent guesses whether a card with that name is in your hand. You may reveal your hand. If you do
/// and your opponent guessed wrong, draw a card." (CR 201.4, 701.20a, 121.1): the opponent guesses knowing the name, and the
/// offer to reveal is made whatever the guess was, so it tells nothing of the hand. Without the reveal nothing is drawn, right guess or
/// wrong. An empty hand can be revealed too, and holds no card with the name.
fn guess_then_may_reveal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let Some(name) = effects::name_a_card(g, item, NameKind::ANY, None)? else { return Ok(()) };
    let guessed_in_hand = effects::ask_may(g, opponent, item.object, Purpose::Ask(&GUESS))?;
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&REVEAL))? {
        return Ok(());
    }
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    g.reveal(you, &hand);
    g.end_sentence();
    let in_hand = hand.iter().any(|&card| library::object_has_name(g, card, name));
    if guessed_in_hand != in_hand {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}"),
        guess_then_may_reveal,
        "{2}, {T}: Choose a card name. Target opponent guesses whether a card with that name is in your hand. You may reveal your hand. If you do and your opponent guessed wrong, draw a card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::LIARS_PENDULUM
};
