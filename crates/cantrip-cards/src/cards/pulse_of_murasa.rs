use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature or land card from a graveyard" (CR 115.1, 404.1): a card in any graveyard that is a creature or a land there.
fn creature_or_land_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Creature, CardType::Land])
}

/// "Return target creature or land card from a graveyard to its owner's hand. You gain 6 life." (CR 400.3, 119.1): the life is gained
/// whether or not the card really went to hand.
fn return_it_and_gain_6_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.return_to_hand(&[card]);
    g.end_sentence();
    g.gain_life(item.controller, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_or_land_card_in_a_graveyard)], return_it_and_gain_6_life),
    ..oracle::PULSE_OF_MURASA
};
