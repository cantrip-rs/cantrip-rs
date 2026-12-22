use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card, then draw a card." (CR 701.9, 121.1).
fn discard_then_draw_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_then_draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], discard_then_draw_one),
    rebound: true,
    ..oracle::FAITHLESS_SALVAGING
};
