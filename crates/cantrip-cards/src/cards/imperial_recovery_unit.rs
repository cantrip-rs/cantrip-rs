use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature or Vehicle card with mana value 2 or less in your graveyard" (CR 115.1, 108.2, 202.3): a card in your graveyard
/// that is a creature or a Vehicle (CR 205.3g, 301.7) whose mana value is 2 or less.
fn creature_or_vehicle_card_in_your_graveyard_with_mana_value_two_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CARD_IN_YOUR_GRAVEYARD.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if targets::is_creature_or_vehicle(&q.chars(id)) && q.mana_value(id) <= 2)
}

/// "Whenever this Vehicle attacks, return target creature or Vehicle card with mana value 2 or less from your graveyard to your
/// hand" (CR 603.2, 400.3). Crew 2 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::return_first_target_to_hand,
            "Whenever this Vehicle attacks, return target creature or Vehicle card with mana value 2 or less from your graveyard to your hand.",
        )
        .targets(&[target(creature_or_vehicle_card_in_your_graveyard_with_mana_value_two_or_less)]),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::IMPERIAL_RECOVERY_UNIT
};
