use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Choose two target creature cards in your graveyard. Sacrifice a creature. If you do, return the chosen cards to the
/// battlefield tapped." The two cards are targets chosen as the spell is cast (CR 601.2c, 115.3: two different cards), so the
/// creature sacrificed - chosen only now, as it resolves (CR 608.2d, 701.21a), and on the battlefield then - can never be one
/// of them. The sacrifice is not optional: a creature is sacrificed if you control one you can sacrifice. Only if one really
/// was (CR 608.2c) do the targets still legal (CR 608.2b: one gone, the other still returns) enter, tapped, in one event
/// (CR 603.6a: each sees the other enter), under your control (CR 110.2a).
fn sacrifice_to_return_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let sacrificed = sacrifice_chosen(g, you, item.object, 1, |chars| chars.is(CardType::Creature))?;
    if sacrificed.is_empty() {
        return Ok(());
    }
    let cards: Vec<(ObjectId, PlayerId, bool)> = targets::legal_objects(g, item).into_iter().map(|card| (card, you, true)).collect();
    g.put_all_onto_battlefield_as(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(2, 2)], sacrifice_to_return_two),
    ..oracle::VICTIMIZE
};
