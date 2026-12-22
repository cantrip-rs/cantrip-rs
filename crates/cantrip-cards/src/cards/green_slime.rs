use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, foretell, triggers};
use cantrip_oracle as oracle;

/// "Target activated or triggered ability from an artifact or enchantment source" (CR 115.1, 113.3, 113.7a): an ability on the
/// stack (a mana ability never is, CR 605.3b) whose source is an artifact or an enchantment, as it last existed if it has left
/// the battlefield. The shared `targets::activated_ability_from_an_artifact_source` is activated-only and artifact-only.
fn activated_or_triggered_ability_from_an_artifact_or_enchantment(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Ability(serial) = t else { return false };
    q.state().stack.iter().any(|i| {
        i.kind != StackKind::Spell
            && i.serial == serial
            && (q.chars(i.object).is(CardType::Artifact) || q.chars(i.object).is(CardType::Enchantment))
    })
}

/// "Counter target activated or triggered ability from an artifact or enchantment source. If a permanent's ability is countered
/// this way, destroy that permanent." (CR 701.6, 701.8): the ability's source is the permanent, which is destroyed only if it is
/// still on the battlefield; a source that left, or a target gone as this resolves (CR 608.2b), is left alone.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(countered) = counter_target_ability(g, item, 0) else { return Ok(()) };
    if g.obj(countered.object).zone.is(ZoneKind::Battlefield) {
        g.destroy(countered.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        foretell::ABILITY,
        triggered(
            triggers::THIS_ENTERS,
            effect,
            "When this creature enters, counter target activated or triggered ability from an artifact or enchantment source. If a permanent's ability is countered this way, destroy that permanent.",
        )
        .targets(&[target(activated_or_triggered_ability_from_an_artifact_or_enchantment)]),
    ],
    foretell: Some(mana("{G}")),
    ..oracle::GREEN_SLIME
};
