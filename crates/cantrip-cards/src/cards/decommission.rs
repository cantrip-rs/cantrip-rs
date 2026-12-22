use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, history, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. Revolt — If a permanent left the battlefield under your control this turn, you gain
/// 3 life." (CR 701.8a, 207.2c): the revolt condition is read as the spell resolves (CR 608.2c), after the destruction; a permanent
/// that left under the caster's control earlier this turn counts though it is gone now, and an opponent's permanent does not.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    if history::permanent_left_battlefield_this_turn(g, item.controller) {
        effects::gain_life_amount::<3>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effect), ..oracle::DECOMMISSION };
