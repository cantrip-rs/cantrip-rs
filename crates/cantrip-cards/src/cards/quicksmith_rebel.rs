use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target artifact you control gains \"{T}: This artifact deals 2 damage to any target\" for as long as you control this creature"
/// (CR 611.2b, 613.1f): the card's delayed ability 0, its source the artifact, which deals the damage (CR 113.7). It ends the first time
/// you stop controlling this creature, and is never gained if that was before the ability resolved (the rulings).
fn artifact_gains_the_damage_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, artifact, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::WhileSourceControlled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        artifact_gains_the_damage_ability,
        "When this creature enters, target artifact you control gains \"{T}: This artifact deals 2 damage to any target\" for as long as you control this creature.",
    )
    .targets(&[targets::ARTIFACT_YOU_CONTROL])],
    delayed: &[ability(TAP, effects::damage_first_target::<2>, "{T}: This artifact deals 2 damage to any target.").targets(&[targets::ANY])],
    ..oracle::QUICKSMITH_REBEL
};
