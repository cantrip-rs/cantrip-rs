use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, triggers};
use cantrip_oracle as oracle;

const GUESS: Question =
    Question::new("Guess", "is the chosen card's mana value greater than 4?", "A wrong guess lets them cast it without paying its mana cost", "Greater", "Not greater")
        .no_default();

/// "Choose a card in your hand. That player guesses whether the card's mana value is greater than 4. If the player guessed wrong, you may
/// cast the card without paying its mana cost." The question names no card, only that one was chosen, and the card is revealed only by being
/// cast (the ruling): its controller is asked about the cast after every guess, with nothing to choose after a right one or when the card
/// can't be cast (CR 400.2), so being asked tells the other players nothing.
fn pose_the_predicament(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.hand_of(you).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Choose, hand, select::cards(select::exactly(1)))?;
    let (Some(&card), Some(guesser)) = (chosen.first(), item.subject.player()) else { return Ok(()) };
    if !players::reached(g, guesser) {
        return Ok(());
    }
    let greater = effects::ask_may(g, guesser, item.object, Purpose::Ask(&GUESS))?;
    if greater != (g.mana_value(card) > 4) {
        choose::cast_up_to_free(g, you, item.object, &[card], 1)
    } else {
        let nothing = Selection::listed(select::up_to(1), &[card], Vec::new());
        choose::select(g, you, item.object, Purpose::CastFree, vec![card], nothing)?;
        Ok(())
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        pose_the_predicament,
        "Whenever this creature deals combat damage to a player, choose a card in your hand. That player guesses whether the card's mana value is greater than 4. If the player guessed wrong, you may cast the card without paying its mana cost.",
    )],
    ..oracle::MASTER_OF_PREDICAMENTS
};
