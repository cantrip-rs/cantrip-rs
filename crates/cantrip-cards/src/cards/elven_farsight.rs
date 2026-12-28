use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

const MAY_REVEAL: Question = Question::new(
    "Reveal",
    "reveal the top card of your library?",
    "If it is a creature card, you draw a card",
    "Reveal it",
    "Don't reveal it",
);

/// "Scry 3, then you may reveal the top card of your library. If a creature card is revealed this way, draw a card." (CR 701.22a,
/// 701.20a, 121.1): the card revealed is the one the scry left on top, and stays there unless it is drawn.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 3)?;
    let Some(top) = library::may_reveal_top_card(g, item, &MAY_REVEAL)? else { return Ok(()) };
    if g.chars(top).is(CardType::Creature) { effects::draw(g, item, 1) } else { Ok(()) }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ELVEN_FARSIGHT };
