use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, tokens, triggers};
use cantrip_oracle as oracle;

const GUESS: Question = Question::new(
    "Guess",
    "is the chosen card's mana value greater than the number of artifacts The Seventh Doctor's controller controls?",
    "A wrong guess lets them cast it without paying its mana cost",
    "Greater",
    "Not greater",
)
.no_default();

/// "Choose a card in your hand. Defending player guesses whether that card's mana value is greater than the number of artifacts you control.
/// If they guessed wrong, you may cast it without paying its mana cost. If you don't cast a spell this way, investigate." The question names
/// no card, only that one was chosen (the 2023-10-13 ruling: it is set apart face down), and whether the guess was right needn't be told:
/// its controller is asked about the cast after every guess, with nothing to choose after a right one or when the card can't be cast, as for
/// any choice over a hidden card (`choose::cards_from`, CR 400.2), so being asked tells the other players nothing.
/// The controller investigates whenever no spell was cast: after a right guess, a land, a cast given up or an empty hand.
fn guess_the_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.hand_of(you).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Choose, hand, select::cards(select::exactly(1)))?;
    if let (Some(&card), Some(guesser)) = (chosen.first(), g.defending_player(item.object))
        && players::reached(g, guesser)
    {
        let greater = effects::ask_may(g, guesser, item.object, Purpose::Ask(&GUESS))?;
        let artifacts = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Artifact)).count() as u32;
        if greater != (g.mana_value(card) > artifacts) {
            choose::cast_up_to_free(g, you, item.object, &[card], 1)?;
            if !is_live(g, card) {
                return Ok(());
            }
        } else {
            choose::cards_from(g, you, item.object, Purpose::CastFree, vec![card], Vec::new(), 1, true)?;
        }
    }
    tokens::investigate(g, you)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        guess_the_card,
        "Whenever The Seventh Doctor attacks, choose a card in your hand. Defending player guesses whether that card's mana value is greater than the number of artifacts you control. If they guessed wrong, you may cast it without paying its mana cost. If you don't cast a spell this way, investigate.",
    )],
    ..oracle::THE_SEVENTH_DOCTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
