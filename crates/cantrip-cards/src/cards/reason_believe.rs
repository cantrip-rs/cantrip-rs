use cantrip_api::*;
use cantrip_mechanics::{effects, top_of_library};
use cantrip_oracle as oracle;

/// "Scry 3." (CR 701.22a)
fn reason(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 3)
}

pub static REASON: CardDef = CardDef { spell: spell(&[], reason), ..oracle::REASON };

static BELIEVE_QUESTION: Question =
    Question::new("Battlefield", "put it onto the battlefield?", "", "Put it onto the battlefield", "Put it into your hand");

/// "Look at the top card of your library. You may put it onto the battlefield if it's a creature card. If you don't, put it
/// into your hand." (CR 701.20a, 400.2): the card is looked at, and the question is asked whatever the card is, so the other
/// seats cannot tell from it whether the card is a creature; a yes to a card that is not a creature puts
/// it into the hand, and so does a creature card that something kept from entering.
fn believe(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.look_at(you, &[top]);
    let yes = effects::ask_may(g, you, item.object, Purpose::Ask(&BELIEVE_QUESTION))?;
    let entered = yes && g.chars(top).is(CardType::Creature) && {
        let new = g.put_onto_battlefield(top, you, false)?;
        g.is_on_battlefield(new)
    };
    if !entered {
        let card = g.found_after_move(top).unwrap_or(top);
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static BELIEVE: CardDef = CardDef { spell: spell(&[], believe), ..oracle::BELIEVE };

pub static CARD: CardDef = CardDef { split: Some((&REASON, &BELIEVE)), ..oracle::REASON_BELIEVE };
pub static EXTRA: &[&CardDef] = &[&REASON, &BELIEVE];
