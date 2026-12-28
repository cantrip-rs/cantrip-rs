use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature card of the chosen type from your graveyard" (CR 115.1, 205.3m): the type chosen as this entered, a card
/// with every creature type (changeling, CR 702.73a) among them.
fn creature_card_of_the_chosen_type(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.state().chosen_subtype(q.linked_to(asker)).is_some_and(|chosen| q.chars(id).has_subtype(chosen)))
}

pub static CARD: CardDef = CardDef {
    enters: Some(chosen_type::enters_choosing_a_creature_type),
    abilities: &[triggered(triggers::YOUR_END_STEP, effects::return_first_target_to_battlefield_with_counters::<{ CounterKind::Finality as usize }, 1>, "At the beginning of your end step, return target creature card of the chosen type from your graveyard to the battlefield with a finality counter on it.")
        .targets(&[target(creature_card_of_the_chosen_type)])],
    ..oracle::FROM_THE_RUBBLE
};
