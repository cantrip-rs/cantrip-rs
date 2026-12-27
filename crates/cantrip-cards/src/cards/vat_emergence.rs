use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put target creature card from a graveyard onto the battlefield under your control. Proliferate." The creature enters
/// first, then the proliferate, which takes no target and may choose the creature that just arrived (CR 608.2c). If the
/// target has left the graveyard by then, the whole spell does nothing (CR 608.2b).
fn put_then_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_battlefield(g, item)?;
    g.end_sentence();
    effects::proliferate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD], put_then_proliferate),
    ..oracle::VAT_EMERGENCE
};
