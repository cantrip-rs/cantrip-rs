use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target artifact you control gains '{T}: Draw a card' for as long as you control this creature" (CR 611.2b, 613.1f): it never
/// gains it if you no longer control the Spy as this resolves, and loses it for good once you don't.
fn target_gains_the_draw_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, artifact, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::WhileSourceControlled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        target_gains_the_draw_ability,
        "When this creature enters, target artifact you control gains \"{T}: Draw a card\" for as long as you control this creature.",
    )
    .targets(&[targets::ARTIFACT_YOU_CONTROL])],
    delayed: &[ability(TAP, |g, item| effects::draw(g, item, 1), "{T}: Draw a card.")],
    ..oracle::QUICKSMITH_SPY
};
