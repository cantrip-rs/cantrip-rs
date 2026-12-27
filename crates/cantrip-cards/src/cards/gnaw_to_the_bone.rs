use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects, flashback};
use cantrip_oracle as oracle;

/// "You gain 2 life for each creature card in your graveyard" (CR 119.3): the creature cards in its controller's graveyard as it resolves.
fn gain_two_per_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = creature_cards_in_graveyard(g, item.controller);
    effects::gain_life(g, item, 2 * count as i32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_two_per_creature_card),
    ways: &[flashback::way(cost("{2}{G}"), "Flashback {2}{G}")],
    ..oracle::GNAW_TO_THE_BONE
};
