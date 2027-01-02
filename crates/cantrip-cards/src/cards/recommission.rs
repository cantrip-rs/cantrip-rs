use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "If a creature enters this way, it enters with an additional +1/+1 counter on it" (CR 614.1c, 614.12): judged on the permanent as
/// it would enter, so an artifact March of the Machines makes a creature gets one (the 2022-10-14 ruling).
const IF_CREATURE: &[(CounterKind, EnteringIs)] = &[(CounterKind::PlusOne, EnteringIs::Type(CardType::Creature))];

/// "Target artifact or creature card with mana value 3 or less from your graveyard" (CR 115.1, 202.3).
fn artifact_or_creature_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard_with_mana_value_at_most(q, asker, t, &[CardType::Artifact, CardType::Creature], 3)
}

/// "Return target artifact or creature card with mana value 3 or less from your graveyard to the battlefield." (CR 608.2b, 110.2a)
fn return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield_with_counters_if(item, card, item.controller, false, CountersIf { amount: 1, parts: IF_CREATURE })?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(artifact_or_creature_card)], return_it), ..oracle::RECOMMISSION };
