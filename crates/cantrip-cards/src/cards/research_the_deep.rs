use cantrip_api::*;
use cantrip_mechanics::{clash, effects};
use cantrip_oracle as oracle;

/// "Draw a card. Clash with an opponent. If you win, return Research the Deep to its owner's hand" (CR 121.1, 701.30): the draw
/// comes first, then the clash, and a spell returned by it goes from the stack to the hand, never to the graveyard (CR 400.3).
fn draw_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    clash::return_this_spell_if_you_win(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_and_clash), ..oracle::RESEARCH_THE_DEEP };
