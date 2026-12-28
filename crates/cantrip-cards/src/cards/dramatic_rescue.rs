use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. You gain 2 life." (CR 400.3, 119.3): the creature goes back first, then the life
/// is gained. With its one target illegal the spell does not resolve, so no life is gained (CR 608.2b).
fn return_creature_and_gain_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    effects::gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], return_creature_and_gain_2_life),
    ..oracle::DRAMATIC_RESCUE
};
