use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw a card" (CR 121.1). Evermind has no mana cost, which can't be paid (CR 118.6), so it does this only spliced onto an
/// Arcane spell (CR 702.47a).
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_a_card), splice: Some(Splice::onto_arcane(cost("{1}{U}"))), ..oracle::EVERMIND };
