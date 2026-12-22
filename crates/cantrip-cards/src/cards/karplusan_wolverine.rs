use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, rampage, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("DealDamage", "have this creature deal 1 damage to the target?", "", "Deal damage", "Don't").no_default();

/// "You may have it deal 1 damage to any target" (CR 603.5, 120.3): the target is chosen as the ability is put on the stack, and
/// whether the damage is dealt as it resolves.
fn may_deal_1_damage_to_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        damage_target(g, item, 0, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        may_deal_1_damage_to_target,
        "Whenever this creature becomes blocked, you may have it deal 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::KARPLUSAN_WOLVERINE
};
