use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// The third slot of "three target cards from an opponent's graveyard" (CR 115.3, 601.2c): a card of the graveyard the first slot's
/// card is in, and neither card chosen before it.
fn third_card_in_the_same_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::another_card_in_the_same_graveyard(q, asker, t) && !q.chosen_targets().contains(&t)
}

/// "{T}: Return three target cards from an opponent's graveyard to their hand. Return target creature card from your graveyard to
/// the battlefield." (CR 608.2b): the cards of slots 0 to 2 go to their owners' hands together, and the creature of slot 3 returns
/// to the battlefield under the ability's controller. A card that is gone when the ability resolves is left out and the others still move.
fn return_three_cards_to_hand_then_creature_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = [0, 1, 2].into_iter().filter_map(|slot| targets::object(g, item, slot)).collect();
    g.return_to_hand(&cards);
    let Some(card) = targets::object(g, item, 3) else { return Ok(()) };
    g.put_onto_battlefield(card, item.controller, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        return_three_cards_to_hand_then_creature_to_battlefield,
        "{T}: Return three target cards from an opponent's graveyard to their hand. Return target creature card from your graveyard to the battlefield.",
    )
    .targets(&[
        targets::CARD_IN_AN_OPPONENTS_GRAVEYARD,
        targets::ANOTHER_CARD_IN_THE_SAME_GRAVEYARD,
        target(third_card_in_the_same_graveyard),
        targets::CREATURE_CARD_IN_YOUR_GRAVEYARD,
    ])],
    ..oracle::PULSEMAGE_ADVOCATE
};
