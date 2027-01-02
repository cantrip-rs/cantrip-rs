use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target non-Rogue creature card with equal or lesser power from your graveyard" (CR 115.1, 205.3m, 113.7a): this has died,
/// so what it became is excluded by "another", whatever the card is; its power is the last it had on the battlefield (the
/// 2022-04-29 ruling), the card's the one it has in the graveyard.
fn another_non_rogue_creature_card_with_equal_or_lesser_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if !q.found_all_after_move(asker.source).contains(&id)
            && !q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Rogue))
            && q.chars(id).power.unwrap_or(0) <= targets::power_or_last_known(q, asker.source))
}

/// Deathtouch is a core keyword. Connive is CR 701.50.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES,
            effects::this_connives,
            "Whenever another nontoken creature you control dies, this creature connives.",
        ),
        triggered(
            triggers::THIS_DIES,
            effects::return_first_target_to_battlefield,
            "When this creature dies, return another target non-Rogue creature card with equal or lesser power from your graveyard to the battlefield.",
        )
        .targets(&[target(another_non_rogue_creature_card_with_equal_or_lesser_power)]),
    ],
    ..oracle::BODY_LAUNDERER
};
