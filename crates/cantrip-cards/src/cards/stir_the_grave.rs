use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature card with mana value X or less from your graveyard": X is the one announced for this spell (CR 601.2b).
fn creature_card_with_mana_value_x_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && t.object().is_some_and(|id| targets::mana_value_is_x_or_less(q, id))
}

/// "Return target creature card with mana value X or less from your graveyard to the battlefield" (CR 107.3a, 115.1, 400.3): an X
/// sorcery whose target is chosen after X is announced (CR 601.2b-c), judged again as it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_card_with_mana_value_x_or_less)], effects::return_first_target_to_battlefield),
    late_targets: true,
    ..oracle::STIR_THE_GRAVE
};
