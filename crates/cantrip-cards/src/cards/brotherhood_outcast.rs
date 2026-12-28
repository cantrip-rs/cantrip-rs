use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target Aura or Equipment card with mana value 3 or less from your graveyard" (CR 115.1, 202.3): the two subtypes are an
/// enchantment type and an artifact type, which no text-changing effect changes (CR 612.2).
fn aura_or_equipment_card_with_mana_value_3_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[])
        && matches!(t, Target::Object(id) if {
            let chars = q.chars(id);
            (chars.has_subtype(Subtype::Aura) || chars.has_subtype(Subtype::Equipment)) && q.mana_value(id) <= 3
        })
}

/// An Aura returned this way isn't cast, so it targets nothing: its controller chooses what it enchants as it enters, and it stays in
/// the graveyard if there is nothing it can (CR 303.4f, 303.4g).
static MODES: ModalDef = modes(&[
    mode(
        effects::return_first_target_to_battlefield,
        "Return target Aura or Equipment card with mana value 3 or less from your graveyard to the battlefield.",
    )
    .targets(&[target(aura_or_equipment_card_with_mana_value_3_or_less)]),
    mode(
        effects::put_counters_on_target::<{ CounterKind::Shield as usize }, 1>,
        "Put a shield counter on target creature. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)",
    )
    .targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODES,
        "When this creature enters, choose one —\n• Return target Aura or Equipment card with mana value 3 or less from your graveyard to the battlefield.\n• Put a shield counter on target creature. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)",
    )],
    ..oracle::BROTHERHOOD_OUTCAST
};
