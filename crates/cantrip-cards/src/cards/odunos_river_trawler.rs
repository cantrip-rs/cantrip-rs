use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target enchantment creature card from your graveyard" (CR 115.1): a creature card in your graveyard that is also an
/// enchantment (CR 205.2a, 205.3).
fn enchantment_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Enchantment))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::return_first_target_to_hand,
            "When this creature enters, return target enchantment creature card from your graveyard to your hand.",
        )
        .targets(&[target(enchantment_creature_card_in_your_graveyard)]),
        ability(
            cost("{W}").and(SACRIFICE_THIS),
            effects::return_first_target_to_hand,
            "{W}, Sacrifice this creature: Return target enchantment creature card from your graveyard to your hand.",
        )
        .targets(&[target(enchantment_creature_card_in_your_graveyard)]),
    ],
    ..oracle::ODUNOS_RIVER_TRAWLER
};
