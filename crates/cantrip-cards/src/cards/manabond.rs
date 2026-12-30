use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealHandForLands",
    "reveal your hand and put its lands onto the battlefield?",
    "Your lands enter the battlefield, then you discard your hand",
    "Reveal",
    "Don't reveal",
);

/// "You may reveal your hand and put all land cards from it onto the battlefield. If you do, discard your hand." (CR 118.12,
/// 701.20a, 701.9a): the lands enter together, none as a land play (CR 305.1, 305.4), and what is left of the hand is
/// discarded. Asked whatever the hand holds, which is hidden (CR 400.2); "if you do" is the choice to do it.
fn reveal_hand_put_lands_and_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&REVEAL))? {
        return Ok(());
    }
    let hand = g.hand_of(you).to_vec();
    if !hand.is_empty() {
        g.reveal(you, &hand);
    }
    let lands: Vec<(ObjectId, PlayerId)> = hand.into_iter().filter(|&id| g.chars(id).is(CardType::Land)).map(|id| (id, you)).collect();
    g.put_all_onto_battlefield(&lands)?;
    g.end_sentence();
    g.discard_hand(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        reveal_hand_put_lands_and_discard,
        "At the beginning of your end step, you may reveal your hand and put all land cards from it onto the battlefield. If you do, discard your hand.",
    )],
    ..oracle::MANABOND
};
