use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Target permanent card with mana value 2 or less from your graveyard" (CR 115.1, 202.3, 400.1): a permanent card in the
/// caster's own graveyard whose mana value is at most 2, judged as the trigger is put on the stack.
fn permanent_card_in_your_graveyard_with_mana_value_2_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_card_in_your_graveyard_with_mana_value_at_most(q, asker, t, 2)
}

/// "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, return target permanent
/// card with mana value 2 or less from your graveyard to the battlefield." (CR 207.2c, 603.4, 608.2b): the "if" is checked as the
/// trigger goes on the stack and again as it resolves; a permanent of an opponent's does not count, and the returned card enters
/// under its owner's control (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_battlefield,
        "Revolt \u{2014} When this creature enters, if a permanent left the battlefield under your control this turn, return target permanent card with mana value 2 or less from your graveyard to the battlefield.",
    )
    .targets(&[target(permanent_card_in_your_graveyard_with_mana_value_2_or_less)])
    .condition(history::disappear)],
    ..oracle::RENEGADE_RALLIER
};
