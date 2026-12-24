use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, top_of_library, triggers};
use cantrip_oracle as oracle;

const IF_RIGHT: &str = "If you guess right, Gollum is removed from combat. Otherwise, its controller draws a card and Gollum can't be blocked this turn";
/// What the opponent is asked, by the kind chosen: the choice is made in the open, so the question names it.
static IS_IT_A_LAND: Question = Question::new("Guess", "guess whether the top card of its controller's library is a land card", IF_RIGHT, "It's a land", "It's not a land");
static IS_IT_A_NONLAND: Question = Question::new("Guess", "guess whether the top card of its controller's library is a nonland card", IF_RIGHT, "It's a nonland", "It's not a nonland");

/// "Look at the top two cards of your library, put them back in any order, then choose land or nonland. An opponent guesses whether
/// the top card of your library is the chosen kind. Reveal that card. If they guessed right, remove Gollum from combat.
/// Otherwise, you draw a card and Gollum can't be blocked this turn." (CR 608.2c, 608.2d, 701.20a): which opponent guesses is
/// left to the ability's controller, asked only when there are several. The card is revealed whatever the guess was, and with
/// no card in the library no guess is right (the rulings).
fn opponent_guesses_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 2);
    g.look_at(you, &looked);
    let order = library::ask_library_order(g, you, item.object, &looked, DestinationKind::LibraryTop)?;
    g.arrange_library(you, &order, &[]);
    let gollum = g.card_id(&CARD);
    let land = choose::option(g, you, item.object, gollum, 0..2)? == 0;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let guesser = match opponents[..] {
        [only] => Some(only),
        _ => choose::player(g, you, item.object, opponents, "guesses the kind of the top card of your library", 0)?,
    };
    let Some(guesser) = guesser else { return Ok(()) };
    let guess = effects::ask_may(g, guesser, item.object, Purpose::Ask(if land { &IS_IT_A_LAND } else { &IS_IT_A_NONLAND }))?;
    let top = top_of_library(g, you, 1);
    g.reveal(you, &top);
    let right = top.first().is_some_and(|&card| (g.chars(card).is(CardType::Land) == land) == guess);
    if right {
        g.remove_from_combat(item.object);
        return Ok(());
    }
    g.draw(you, 1);
    effects::this_cant_be_blocked_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    labels: &["Land", "Nonland"],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        opponent_guesses_the_top_card,
        "Whenever Gollum attacks, look at the top two cards of your library, put them back in any order, then choose land or nonland. An opponent guesses whether the top card of your library is the chosen kind. Reveal that card. If they guessed right, remove Gollum from combat. Otherwise, you draw a card and Gollum can't be blocked this turn.",
    )],
    ..oracle::GOLLUM_SCHEMING_GUIDE
};
