use cantrip_api::*;
use cantrip_mechanics::{effects, two_less_with_delirium};
use cantrip_oracle as oracle;

/// "Draw three cards." (CR 121.1)
fn draw_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_three),
    own_cost_changes: &[two_less_with_delirium],
    ..oracle::SCOUR_THE_LABORATORY
};
