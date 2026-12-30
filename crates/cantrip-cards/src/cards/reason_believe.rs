use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Scry 3." (CR 701.22a)
fn reason(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 3)
}

pub static REASON: CardDef = CardDef { spell: spell(&[], reason), ..oracle::REASON };

static BELIEVE_QUESTION: Question =
    Question::new("Battlefield", "put it onto the battlefield?", "", "Put it onto the battlefield", "Put it into your hand");

/// "Look at the top card of your library. You may put it onto the battlefield if it's a creature card. If you don't, put it
/// into your hand." (CR 701.20a, 118.12): the question is asked whatever the card is, so the other seats cannot tell from it
/// whether the card is a creature.
fn believe(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_onto_battlefield_else_hand(g, item, |c| c.is(CardType::Creature), Purpose::Ask(&BELIEVE_QUESTION), false)
}

pub static BELIEVE: CardDef = CardDef { spell: spell(&[], believe), ..oracle::BELIEVE };

pub static CARD: CardDef = CardDef { split: Some((&REASON, &BELIEVE)), ..oracle::REASON_BELIEVE };
pub static EXTRA: &[&CardDef] = &[&REASON, &BELIEVE];
