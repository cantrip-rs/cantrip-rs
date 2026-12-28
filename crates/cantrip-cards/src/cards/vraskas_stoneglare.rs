use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{destroy_target, effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. You gain life equal to its toughness. You may search your library and/or graveyard for a card named Vraska,
/// Regal Gorgon, reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 701.8a, 119.3, 701.23, 701.24).
/// The toughness is the creature's as it last existed on the battlefield, or its present one if it was not destroyed (CR 608.2h).
fn stoneglare(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    destroy_target(g, item, 0);
    g.end_sentence();
    effects::gain_life_equal_to_toughness_of(g, item.controller, creature)?;
    let (may, ask, rule) = named_card_search!("Vraska, Regal Gorgon");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], stoneglare), ..oracle::VRASKAS_STONEGLARE };
