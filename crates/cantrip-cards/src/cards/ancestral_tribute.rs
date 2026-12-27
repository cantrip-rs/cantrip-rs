use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

/// "You gain 2 life for each card in your graveyard" (CR 119.3): the cards in its controller's graveyard as it resolves.
fn gain_two_per_card_in_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.state().graveyard_cards(item.controller).count() as i32;
    effects::gain_life(g, item, 2 * count)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_two_per_card_in_graveyard),
    ways: &[flashback::way(cost("{9}{W}{W}{W}"), "Flashback {9}{W}{W}{W}")],
    ..oracle::ANCESTRAL_TRIBUTE
};
