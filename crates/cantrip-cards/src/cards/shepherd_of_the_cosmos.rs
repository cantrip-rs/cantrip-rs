use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, targets, triggers};
use cantrip_oracle as oracle;

/// "Target permanent card with mana value 2 or less from your graveyard" (CR 115.1, 202.3): a permanent card (an artifact, creature,
/// land, or other permanent type) in your graveyard whose mana value is 2 or less, judged again as the ability resolves (CR 608.2b).
fn permanent_card_in_your_graveyard_with_mana_value_2_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_card_in_your_graveyard_with_mana_value_at_most(q, asker, t, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        foretell::ABILITY,
        triggered(
            triggers::THIS_ENTERS,
            effects::return_first_target_to_battlefield,
            "When this creature enters, return target permanent card with mana value 2 or less from your graveyard to the battlefield.",
        )
        .targets(&[target(permanent_card_in_your_graveyard_with_mana_value_2_or_less)]),
    ],
    foretell: Some(mana("{3}{W}")),
    ..oracle::SHEPHERD_OF_THE_COSMOS
};
