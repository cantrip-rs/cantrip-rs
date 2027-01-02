use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gains shadow until end of turn." (CR 611.2a, 702.28) "Draw a card." (CR 608.2c). With its one target
/// illegal the spell doesn't resolve and nothing is drawn (CR 608.2b).
fn gain_shadow_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Shadow]).0 }>(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], gain_shadow_then_draw), ..oracle::SHADOW_RIFT };
