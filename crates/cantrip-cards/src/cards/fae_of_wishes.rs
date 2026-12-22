use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{effects, outside, select};
use cantrip_oracle as oracle;

/// "A noncreature card": a card that is not a creature (CR 205.2a), a land included, judged on the card as it is outside the game.
fn noncreature(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| !q.chars(card).is(CardType::Creature))
}

const NONCREATURE: select::Part = select::part(&(noncreature as SelectFn), 0, "");
const NONCREATURE_CARD: select::Selection = select::Selection::of(select::up_to(1), &[NONCREATURE]).called("noncreature");

/// The Adventure, Granted: "You may reveal a noncreature card you own from outside the game and put it into your hand." The card
/// chosen is revealed (CR 701.20a) and brought in (CR 400.11b), as Vivien's and Ring of Maruf's outside cards are.
fn may_reveal_noncreature_into_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    outside::may_reveal_card_into_hand(g, item.controller, item.object, Purpose::PutIntoHand, NONCREATURE_CARD)
}

pub static GRANTED: CardDef = CardDef {
    spell: spell(&[], may_reveal_noncreature_into_hand),
    ..oracle::GRANTED
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}").and(discard_cards(2)),
        effects::return_this_to_hand,
        "{1}{U}, Discard two cards: Return this creature to its owner's hand.",
    )],
    adventure: Some(&GRANTED),
    ..oracle::FAE_OF_WISHES
};

pub static EXTRA: &[&CardDef] = &[&GRANTED];
