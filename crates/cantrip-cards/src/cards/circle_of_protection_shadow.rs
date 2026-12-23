use cantrip_api::*;
use cantrip_mechanics::{prevention, select, targets};
use cantrip_oracle as oracle;

/// "A creature of your choice with shadow" (CR 609.7a, 702.28a).
fn creature_with_shadow(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| targets::has_shadow_creature(q, id))
}

/// The chosen source must still be a creature with shadow as it would deal damage (CR 609.7b).
fn from_the_chosen_creature(q: &dyn Query, _: &Asker, chosen: ObjectId, event: &DamageEvent) -> bool {
    prevention::by_chosen_source(q, chosen, event) && targets::has_shadow_creature(q, event.source)
}

/// Choose a creature with shadow as the ability resolves and prevent its next damage to you this turn (CR 609.7a, 615.8).
fn protect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = prevention::SOURCE
        .taking(select::as_many_as_can(1))
        .with(select::part(&(creature_with_shadow as SelectFn), 0, ""))
        .called("creature with shadow");
    prevention::next_time_source_would_damage_you(g, item, 0, rule)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        protect,
        "{1}: The next time a creature of your choice with shadow would deal damage to you this turn, prevent that damage.",
    )],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents damage from the chosen creature with shadow",
        damage: "damage from the chosen creature with shadow",
        applies: from_the_chosen_creature,
        text: "The next time a creature of your choice with shadow would deal damage to you this turn, prevent that damage.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::CIRCLE_OF_PROTECTION_SHADOW
};
