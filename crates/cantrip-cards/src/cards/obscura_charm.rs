use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target multicolored permanent card with mana value 3 or less from your graveyard" (CR 115.1, 105.2, 202.3).
fn multicolored_permanent_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD_WITH_MANA_VALUE_3_OR_LESS.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).colors.iter().count() >= 2)
}

/// "Destroy target creature or planeswalker with mana value 3 or less." (CR 115.1, 202.3).
fn creature_or_planeswalker_mv3(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_OR_PLANESWALKER.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.mana_value(id) <= 3)
}

/// "Return ... to the battlefield tapped" (CR 110.2a): the card in your graveyard is yours, so it enters under your control.
fn return_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_targets_to_battlefield_tapped_under_their_owners(g, item)?;
    Ok(())
}

/// "Choose one" (CR 700.2a).
static MODAL: ModalDef = modes(&[
    mode(return_tapped, "Return target multicolored permanent card with mana value 3 or less from your graveyard to the battlefield tapped.")
        .targets(&[target(multicolored_permanent_card)]),
    mode(effects::counter_first_target, "Counter target instant or sorcery spell.")
        .targets(&[target(targets::instant_or_sorcery_spell_filter)]),
    mode(effects::destroy_first_target, "Destroy target creature or planeswalker with mana value 3 or less.")
        .targets(&[target(creature_or_planeswalker_mv3)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::OBSCURA_CHARM };
