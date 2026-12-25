use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, prevention, select};
use cantrip_oracle as oracle;

/// "A source of your choice of the chosen color" (CR 609.7a): its color as a source of damage.
fn source_of_the_chosen_color(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let chosen = q.state().chosen_color(q.text_linked(choice.source));
    Verdict::each(choice, |id| chosen.is_some_and(|color| q.damage_source_chars(id).colors.has(color)))
}

/// The source must still be of the chosen color as it would deal damage (CR 609.7b).
fn from_the_chosen_source(q: &dyn Query, asker: &Asker, chosen: ObjectId, event: &DamageEvent) -> bool {
    prevention::by_chosen_source(q, chosen, event)
        && q.state().chosen_color(q.linked_to(asker)).is_some_and(|color| q.damage_source_chars(event.source).colors.has(color))
}

fn protect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = prevention::SOURCE
        .taking(select::as_many_as_can(1))
        .with(select::part(&(source_of_the_chosen_color as SelectFn), 0, ""))
        .called("source of damage of the chosen color");
    prevention::next_time_source_would_damage_you(g, item, 0, rule)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        ability(cost("{1}"), protect, "{1}: The next time a source of your choice of the chosen color would deal damage to you this turn, prevent that damage."),
    ],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents damage from the chosen source of the chosen color",
        damage: "damage from the chosen source of the chosen color",
        applies: from_the_chosen_source,
        text: "The next time a source of your choice of the chosen color would deal damage to you this turn, prevent that damage.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::PRISMATIC_CIRCLE
};
