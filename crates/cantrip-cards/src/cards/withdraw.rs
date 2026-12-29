use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Then return another target creature to its owner's hand unless its controller pays {1}."
/// (CR 400.3, 118.12): two different creatures (CR 115.3), each judged on its own as the spell resolves (CR 608.2b), and the second's
/// controller is asked once the first has gone.
fn return_first_then_second_unless_its_controller_pays(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    effects::return_target_to_hand_unless_its_controller_pays::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN], return_first_then_second_unless_its_controller_pays),
    ..oracle::WITHDRAW
};
