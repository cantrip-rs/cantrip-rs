use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Return a creature you control to its owner's hand, then destroy all creatures." (CR 608.2c, 701.8a): the return first (none if you
/// control no creature), then the destruction of every creature on the battlefield.
fn return_a_creature_you_control_then_destroy_all_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_creature_you_control_to_hand(g, item)?;
    g.end_sentence();
    effects::destroy_all_creatures(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], return_a_creature_you_control_then_destroy_all_creatures),
    ..oracle::TIME_WIPE
};
