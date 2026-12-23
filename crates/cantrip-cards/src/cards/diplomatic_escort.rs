use cantrip_api::*;
use cantrip_mechanics::{counter_target_spell_or_ability, targets};
use cantrip_oracle as oracle;

/// "A spell or ability that targets a creature" (CR 115.1): whoever controls the creature.
fn spell_or_ability_that_targets_a_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::spell_or_ability_with_a_target(q, t, |target| targets::creature_filter(q, asker, target))
}

/// "Counter target spell or ability" (CR 701.6, 608.2b): the spell, or the activated or triggered ability, in the first target slot.
fn counter_spell_or_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_spell_or_ability(g, item, 0);
    Ok(())
}

/// "{U}, {T}, Discard a card: Counter target spell or ability that targets a creature." (CR 602.2, 701.9a): the discard is paid as a
/// cost, so the Escort must have a card in hand, and the tap means it cannot be used while it is summoning sick (CR 302.6).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(TAP).and(discard_cards(1)),
        counter_spell_or_ability,
        "{U}, {T}, Discard a card: Counter target spell or ability that targets a creature.",
    )
    .targets(&[target(spell_or_ability_that_targets_a_creature)])],
    ..oracle::DIPLOMATIC_ESCORT
};
