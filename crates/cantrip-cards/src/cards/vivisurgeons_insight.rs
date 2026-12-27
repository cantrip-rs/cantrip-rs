use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw three cards. Proliferate." (CR 701.34a): the draw comes first, and the proliferate is a choice of any number, including none.
fn draw_three_then_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)?;
    g.end_sentence();
    effects::proliferate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_three_then_proliferate),
    ..oracle::VIVISURGEONS_INSIGHT
};
