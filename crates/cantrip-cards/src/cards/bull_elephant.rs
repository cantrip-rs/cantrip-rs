use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets::filters, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Sacrifice it unless you return two Forests you control to their owner's hand" (CR 118.12, 608.2c): the return is a payment, so a
/// player with fewer than two Forests isn't asked (CR 118.3) and the Elephant is sacrificed.
fn sacrifice_unless_two_forests_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, return_to_hand(2, filters::land_type::<{ lands::sub(Subtype::Forest) }>))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        sacrifice_unless_two_forests_return,
        "When this creature enters, sacrifice it unless you return two Forests you control to their owner's hand.",
    )],
    ..oracle::BULL_ELEPHANT
};
