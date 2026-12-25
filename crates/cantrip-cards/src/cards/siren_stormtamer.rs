use cantrip_api::*;
use cantrip_mechanics::{counter_target_spell_or_ability, targets};
use cantrip_oracle as oracle;

/// "A spell or ability that targets you or a creature you control" (CR 115.1): "you" and "you control" are the controller of the
/// Stormtamer's ability.
fn spell_or_ability_that_targets_you_or_a_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::spell_or_ability_with_a_target(q, t, |target| match target {
        Target::Player(player) => player == asker.controller,
        Target::Object(id) => targets::creature_filter(q, asker, target) && q.controller(id) == asker.controller,
        _ => false,
    })
}

/// "Counter target spell or ability" (CR 701.6, 608.2b): the spell, or the activated or triggered ability, in the first target slot.
fn counter_spell_or_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_spell_or_ability(g, item, 0);
    Ok(())
}

/// "{U}, Sacrifice this creature: Counter target spell or ability that targets you or a creature you control." (CR 602.2, 701.21a):
/// the sacrifice is paid as a cost, so the Stormtamer is gone before the spell or ability is countered.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(SACRIFICE_THIS),
        counter_spell_or_ability,
        "{U}, Sacrifice this creature: Counter target spell or ability that targets you or a creature you control.",
    )
    .targets(&[target(spell_or_ability_that_targets_you_or_a_creature_you_control)])],
    ..oracle::SIREN_STORMTAMER
};
