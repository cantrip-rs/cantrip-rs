use cantrip_api::*;
use cantrip_mechanics::{exile_target, targets::card_in_graveyard, tokens};
use cantrip_oracle as oracle;

/// An artifact card in any graveyard (CR 115.1).
fn artifact_card(q: &dyn Query, _: &Asker, t: Target) -> bool {
    card_in_graveyard(q, t, &[CardType::Artifact])
}

/// "Exile target artifact card from a graveyard. Put a charge counter on this artifact." The second
/// sentence follows the first in order (CR 608.2c) and does not depend on it: a card that could not be exiled leaves the counter.
fn exile_artifact_then_add_charge_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_target(g, item, 0);
    g.end_sentence();
    g.add_counters(item.object, CounterKind::Charge, 1);
    Ok(())
}

/// "Create a 3/3 colorless Phyrexian Golem artifact creature token" (CR 111.1). The {2}, {T}, and charge counter removal are paid as
/// the ability is activated (CR 602.2b).
fn create_a_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PHYREXIAN_GOLEM, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}, {T}"), exile_artifact_then_add_charge_counter, "{2}, {T}: Exile target artifact card from a graveyard. Put a charge counter on this artifact.")
            .targets(&[target(artifact_card)]),
        ability(
            cost("{2}, {T}").and(remove_counters(CounterKind::Charge, 1)),
            create_a_golem,
            "{2}, {T}, Remove a charge counter from this artifact: Create a 3/3 colorless Phyrexian Golem artifact creature token.",
        ),
    ],
    ..oracle::CONVERSION_CHAMBER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
