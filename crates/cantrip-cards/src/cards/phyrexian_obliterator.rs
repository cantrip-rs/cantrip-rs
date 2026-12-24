use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// "That source's controller sacrifices that many permanents of their choice" (CR 701.21a, 608.2h): the player who controls the source
/// as this resolves, or who last did; they sacrifice that many, or all they control when they control no more than that many.
fn that_sources_controller_sacrifices_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(source) = item.subject.object() else { return Ok(()) };
    let player = g.controller(source);
    let count = item.matched_damage_amount();
    sacrifice_chosen(g, player, item.object, count, |_| true).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::a_source_deals_damage_to_this),
        that_sources_controller_sacrifices_that_many,
        "Whenever a source deals damage to this creature, that source's controller sacrifices that many permanents of their choice.",
    )
    .damage_amount()],
    ..oracle::PHYREXIAN_OBLITERATOR
};
