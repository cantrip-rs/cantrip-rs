use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Orcish Cannonade deals 2 damage to any target and 3 damage to you. Draw a card." (CR 120.3, 121.1): the damage to the target and
/// the damage to its controller come from one sentence, then the draw. If the target is gone the spell does nothing: no damage to
/// anyone and no card (CR 608.2b).
fn damage_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_you::<2, 3>(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], damage_then_draw), ..oracle::ORCISH_CANNONADE };
