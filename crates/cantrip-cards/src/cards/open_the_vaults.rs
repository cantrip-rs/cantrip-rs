use cantrip_api::*;
use cantrip_mechanics::graveyards;
use cantrip_oracle as oracle;

/// "Return all artifact and enchantment cards from all graveyards to the battlefield under their owners' control." (CR 110.2a,
/// 101.4): all of them enter at once. An Aura chooses what it enchants as it enters, never a card entering with it, and with
/// nothing to enchant stays in its graveyard (CR 303.4f, 303.4g).
fn return_artifacts_and_enchantments(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = graveyards::cards_in_graveyards(g.state())
        .filter(|&card| g.chars(card).is(CardType::Artifact) || g.chars(card).is(CardType::Enchantment))
        .map(|card| (card, g.obj(card).owner))
        .collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_artifacts_and_enchantments), ..oracle::OPEN_THE_VAULTS };
