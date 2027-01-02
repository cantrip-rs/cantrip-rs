use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, targets};
use cantrip_oracle as oracle;

/// "If a Hero enters this way, it enters with two additional +1/+1 counters on it" (CR 614.1c): judged on the permanent as it
/// enters, the type a word of this text (CR 612.2).
const IF_HERO: &[(CounterKind, EnteringIs)] = &[(CounterKind::PlusOne, EnteringIs::Subtype(Subtype::Hero))];

/// "Return target creature card from your graveyard to the battlefield. If a Hero enters this way, it enters with two additional +1/+1
/// counters on it." (CR 110.2a) under the caster's control.
fn return_target_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield_with_counters_if(item, card, item.controller, false, CountersIf { amount: 2, parts: IF_HERO })?;
    Ok(())
}

/// "This spell costs {2} less to cast if a creature is attacking you." (CR 601.2f): the shared attacker reduction.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::less_if_a_creature_attacks_you::<2>],
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_target_creature_card),
    ..oracle::HEROIC_RETURN
};
