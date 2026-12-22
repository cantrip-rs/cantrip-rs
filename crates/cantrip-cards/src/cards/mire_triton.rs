use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, mill two cards and you gain 2 life." (CR 701.17a, 119.3): the mill, then the life, in printed order.
fn mill_two_and_gain_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::you_mill::<2>(g, item)?;
    effects::gain_life_amount::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, mill_two_and_gain_2, "When this creature enters, mill two cards and you gain 2 life.")],
    ..oracle::MIRE_TRITON
};
