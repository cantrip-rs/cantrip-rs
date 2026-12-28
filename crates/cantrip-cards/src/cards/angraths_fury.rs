use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{damage_target, destroy_target, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Angrath's Fury deals 3 damage to target player or planeswalker. You may search your library and/or graveyard
/// for a card named Angrath, Minotaur Pirate, reveal it, and put it into your hand. If you search your library this way, shuffle."
/// (CR 701.8a, 120.3, 701.23, 701.24). Each target is judged on its own: a gone creature does not stop the damage.
fn fury(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    damage_target(g, item, 1, 3);
    let (may, ask, rule) = named_card_search!("Angrath, Minotaur Pirate");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE, targets::PLAYER_OR_PLANESWALKER], fury), ..oracle::ANGRATHS_FURY };
