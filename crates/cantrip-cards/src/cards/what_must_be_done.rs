use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Let the World Burn — Destroy all artifacts and creatures." (CR 701.8a, 101.4): all at once.
fn let_the_world_burn(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let c = g.chars(id);
            c.is(CardType::Artifact) || c.is(CardType::Creature)
        })
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// "Target historic permanent card from your graveyard" (CR 700.6, 110.4a): a card with a permanent type that is an artifact,
/// legendary or a Saga.
fn historic_permanent_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::any_card_in_your_graveyard(q, asker, t)
        && matches!(t, Target::Object(id) if targets::is_permanent_card(&q.chars(id)) && triggers::is_historic(q, id))
}

const IF_CREATURE: &[(CounterKind, EnteringIs)] = &[(CounterKind::PlusOne, EnteringIs::Type(CardType::Creature))];

/// "Release Juno — Return target historic permanent card from your graveyard to the battlefield. It enters with two additional
/// +1/+1 counters on it if it's a creature." (CR 614.1c, 614.12): judged on the permanent as it would exist.
fn release_juno(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield_with_counters_if(item, card, item.controller, false, CountersIf { amount: 2, parts: IF_CREATURE })?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(let_the_world_burn, "Let the World Burn \u{2014} Destroy all artifacts and creatures."),
    mode(release_juno, "Release Juno \u{2014} Return target historic permanent card from your graveyard to the battlefield. It enters with two additional +1/+1 counters on it if it's a creature.")
        .targets(&[target(historic_permanent_card_in_your_graveyard)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::WHAT_MUST_BE_DONE };
