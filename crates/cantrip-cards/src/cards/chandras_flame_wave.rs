use cantrip_api::*;
use cantrip_mechanics::library::search_zone_and_or_library_to_hand;
use cantrip_mechanics::{effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Chandra's Flame Wave deals 2 damage to target player and each creature that player controls. Search your library and/or graveyard for a
/// card named Chandra, Flame's Fury, reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 120.3,
/// 701.23, 701.24): the player and the creatures are dealt damage in one event, then the mandatory search.
fn flame_wave(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_each_creature_its_player_controls(g, item, 2);
    let (_, ask, rule) = named_card_search!("Chandra, Flame's Fury");
    search_zone_and_or_library_to_hand(g, item.controller, item.object, &[Zone::graveyard(item.controller)], ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], flame_wave), ..oracle::CHANDRAS_FLAME_WAVE };
