use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, tokens, triggers, untapped_artifact_you_control};
use cantrip_oracle as oracle;

/// "You may discard a card. If you do, investigate twice." (CR 701.9, 701.16a): the card is chosen as the ability resolves, and
/// two Clues are made only if one was discarded (`effects::may_discard_a_card`).
fn may_discard_then_investigate_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        tokens::investigate_twice(g, item)?;
    }
    Ok(())
}

/// "Target instant or sorcery spell you control with mana value X" (CR 115.1, 109.5, 107.3a, 202.3): the X announced with the
/// activation (`mana_value_is_x`), the spell one the ability's controller controls and is an instant or a sorcery.
fn instant_or_sorcery_spell_you_control_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL.filter)(q, asker, t) && t.object().is_some_and(|id| targets::mana_value_is_x(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_discard_then_investigate_twice,
            "When this creature enters, you may discard a card. If you do, investigate twice.",
        ),
        ability(
            cost("{T}").and(tap_x_untapped(untapped_artifact_you_control)),
            copy::copy_target_spell,
            "{T}, Tap X untapped artifacts you control: Copy target instant or sorcery spell you control with mana value X. You may choose new targets for the copy.",
        )
        .targets(&[target(instant_or_sorcery_spell_you_control_with_mana_value_x)])
        .targets_after_x(),
    ],
    ..oracle::RESONANCE_TECHNICIAN
};
