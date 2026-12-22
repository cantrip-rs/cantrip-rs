use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw a card" (CR 121.1).
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_a_card), splice: Some(Splice::onto_instant_or_sorcery(cost("{2}{U}"))), ..oracle::EVERDREAM };
