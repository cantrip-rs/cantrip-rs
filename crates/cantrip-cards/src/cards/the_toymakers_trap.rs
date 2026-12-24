use cantrip_api::*;
use cantrip_mechanics::{choose, players, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// The numbers to choose from, and the first of the labels that say them as guesses.
const NUMBERS: u8 = 5;

/// The numbers, as indices of `labels`, that have not been chosen for this enchantment (`source`): each choice made for its ability is
/// in the history under the enchantment, whoever controlled it then. One that left the battlefield and came back is a new object
/// with no choices made (CR 400.7, the ruling of 2023-10-13), as is another Trap.
fn not_yet_chosen(q: &dyn Query, source: ObjectId) -> Vec<u8> {
    let card = q.card_id(&CARD);
    (0..NUMBERS)
        .filter(|&number| {
            !q.history().select(EventQuery::kind(EventMask::CHOSE).object(source)).any(|record| {
                matches!(record.event, Event::Chose { source: of, choice: ChoiceMade::Option(c, i, ..), .. } if of == source && c == card && i == number)
            })
        })
        .collect()
}

/// "Secretly choose a number between 1 and 5 that hasn't been chosen. If you do, an opponent guesses which number you chose, then you
/// reveal the number you chose. If they guessed wrong, they lose life equal to the number they guessed and you draw a card. If they
/// guessed right, sacrifice this enchantment." The number, the opponent (the controller's choice of several, CR 608.2d) and the guess
/// are told together once the guess is made (`ChoicesTold::Together`), so the opponent guesses without having seen the number. With
/// all five chosen nothing more happens.
fn choose_a_number_an_opponent_guesses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let numbers = not_yet_chosen(g, item.object);
    if numbers.is_empty() {
        return Ok(());
    }
    let card = g.card_id(&CARD);
    let mut guessed: Option<(PlayerId, u8, u8)> = None;
    g.choosing_in_turn(ChoicesTold::Together, &mut |g| {
        let offered = numbers.iter().map(|&i| Label::Option(card, i)).collect();
        let number = numbers[usize::from(choose::one_of(g, you, item.object, offered)?)];
        let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
        let guesser = match opponents[..] {
            [only] => Some(only),
            _ => choose::player(g, you, item.object, opponents, "guesses the number you chose", 0)?,
        };
        if let Some(guesser) = guesser
            && players::reached(g, guesser)
        {
            let guess = choose::option(g, guesser, item.object, card, NUMBERS..2 * NUMBERS)? - NUMBERS;
            guessed = Some((guesser, number, guess));
        }
        Ok(())
    })?;
    match guessed {
        Some((_, number, guess)) if number == guess => {
            g.sacrifice(you, &[item.object]);
        }
        Some((guesser, _, guess)) => {
            g.lose_life(guesser, i32::from(guess) + 1);
            g.draw(you, 1);
        }
        None => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        choose_a_number_an_opponent_guesses,
        "At the beginning of your upkeep, secretly choose a number between 1 and 5 that hasn't been chosen. If you do, an opponent guesses which number you chose, then you reveal the number you chose. If they guessed wrong, they lose life equal to the number they guessed and you draw a card. If they guessed right, sacrifice this enchantment.",
    )],
    labels: &["1", "2", "3", "4", "5", "Guess 1", "Guess 2", "Guess 3", "Guess 4", "Guess 5"],
    ..oracle::THE_TOYMAKERS_TRAP
};
