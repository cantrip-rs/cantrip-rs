use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to an opponent, sacrifice a land" (CR 603.2, 120.2, 701.21a): any damage to an opponent
/// counts, combat or not, and one trigger goes on the stack for each source of damage event. The Minotaur's controller sacrifices a
/// land of their choice; with no land, nothing happens.
fn controller_sacrifices_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |chars| chars.is(CardType::Land)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        controller_sacrifices_a_land,
        "Whenever this creature deals damage to an opponent, sacrifice a land.",
    )],
    ..oracle::RUINOUS_MINOTAUR
};
