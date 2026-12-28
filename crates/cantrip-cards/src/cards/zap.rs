use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Zap deals 1 damage to any target." then "Draw a card." (CR 120.3): the damage comes first, then the draw. A spell whose one target
/// is illegal as it resolves does nothing at all, the draw included (CR 608.2b).
fn zap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<1>(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], zap), ..oracle::ZAP };
