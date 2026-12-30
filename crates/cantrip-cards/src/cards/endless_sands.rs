use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return each creature card exiled with this land to the battlefield under its owner's control." (CR 607.2a, 400.3.) The land
/// was sacrificed as a cost, and the exile link outlives it (CR 113.7a). Only the creature cards among the linked cards return;
/// the others stay in exile, which is why this is not `effects::return_exiled_to_battlefield`.
fn return_each_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let link = g.linked(item);
    let exiled = g.exiled_with(link);
    let cards: Vec<(ObjectId, PlayerId)> = {
        let q: &dyn Query = g;
        exiled
            .into_iter()
            .filter(|&card| q.chars(card).is(CardType::Creature))
            .map(|card| (card, q.obj(card).owner))
            .collect()
    };
    if !cards.is_empty() {
        g.put_all_onto_battlefield(&cards)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}").and(TAP), effects::exile_first_target_with_this, "{2}, {T}: Exile target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(
            cost("{4}").and(TAP).and(SACRIFICE_THIS),
            return_each_creature_card,
            "{4}, {T}, Sacrifice this land: Return each creature card exiled with this land to the battlefield under its owner's control.",
        ),
    ],
    ..oracle::ENDLESS_SANDS
};
