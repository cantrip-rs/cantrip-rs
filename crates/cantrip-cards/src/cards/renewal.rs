use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, lands, targets};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put that card onto the battlefield, then shuffle. Draw a card at the beginning of
/// the next turn's upkeep." (CR 701.23, 701.24a, 603.7): the search is made as the spell resolves, and the draw is scheduled for
/// the next turn's upkeep.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, false)?;
    delayed::draw_at_next_turns_upkeep(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    // As an additional cost to cast this spell, sacrifice a land (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::land)),
    delayed: &[delayed_trigger(|g, item| effects::draw(g, item, 1), "Draw a card at the beginning of the next turn's upkeep.")],
    ..oracle::RENEWAL
};
