use cantrip_api::*;
use cantrip_mechanics::{casualty, damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Choose target creature or planeswalker. If it was dealt noncombat damage this turn, Grisly Sigil deals 3 damage to it and you gain
/// 3 life. Otherwise, Grisly Sigil deals 1 damage to it and you gain 1 life." (CR 120.2, 120.3, 119.3): the condition is read as the
/// spell resolves, before its own damage, from this turn's damage history (`DamageDealt::combat` is false for noncombat). A target
/// that is no longer legal stops the spell (CR 608.2b), so no life is gained either.
fn sigil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let target = g.state().target(item, 0);
    let noncombat = matches!(target, Target::Object(id)
        if g.history().damage_dealt().any(|d| d.target == Target::Object(id) && !d.combat));
    let amount = if noncombat { 3 } else { 1 };
    damage_target(g, item, 0, amount);
    effects::gain_life(g, item, amount as i32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], sigil),
    optional_cost: Some(casualty::optional::<1>()),
    labels: &["Cast without casualty", "Casualty 1: sacrifice a creature with power 1 or greater"],
    abilities: &[casualty::trigger("Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When you do, copy this spell and you may choose a new target for the copy.)")],
    ..oracle::GRISLY_SIGIL
};
