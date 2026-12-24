use cantrip_api::*;
use cantrip_mechanics::{effects, encore, targets, triggers};
use cantrip_oracle as oracle;

/// "Target permanent card with mana value 4 or less from your graveyard" (CR 110.4a, 115.1, 202.3).
fn permanent_card_in_your_graveyard_with_mana_value_4_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_card_in_your_graveyard_with_mana_value_at_most(q, asker, t, 4)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::return_first_target_to_battlefield,
            "When this creature enters, return target permanent card with mana value 4 or less from your graveyard to the battlefield.",
        )
        .targets(&[target(permanent_card_in_your_graveyard_with_mana_value_4_or_less)]),
        encore::ability(
            mana("{6}{W}{W}"),
            "Encore {6}{W}{W} ({6}{W}{W}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::ANGEL_OF_INDEMNITY
};
