use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("PutOntoBattlefield", "put {subject} onto the battlefield?", "If you don't, it goes into your hand", "Put it onto the battlefield", "Put it into your hand");

/// "Choose target permanent card in your graveyard. If it has mana value 3 or less, you may put it onto the battlefield. If
/// you don't put it onto the battlefield, put it into your hand. You gain 3 life." (CR 202.3, 608.2d, 119.3): a card that
/// can't be put onto the battlefield isn't offered it (CR 608.2d), and goes to the hand. One the player chose to put there
/// that was sent elsewhere instead is no longer in the graveyard and stays where it went.
fn rebirth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if g.mana_value(card) <= 3 && g.could_enter(card, you) && ask_may(g, you, card, Purpose::Ask(&ASK))? {
        g.put_onto_battlefield(card, you, false)?;
    }
    if is_live(g, card) {
        g.return_to_hand(&[card]);
    }
    g.end_sentence();
    effects::gain_life(g, item, 3)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD], rebirth), ..oracle::COSMIC_REBIRTH };
