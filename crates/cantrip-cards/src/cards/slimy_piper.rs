use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it gets +1/+1 until end of turn. If you control four or more creatures, it gets +2/+2 and gains
/// indestructible until end of turn instead" (CR 611.2a): the count is made as the ability resolves, and the second part replaces the first.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if creatures_you_control(g, item.controller) >= 4 {
        effects::this_gets_and_gains_indestructible::<2, 2>(g, item)
    } else {
        effects::this_gets::<1, 1>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow,
        "Whenever this creature attacks, it gets +1/+1 until end of turn. If you control four or more creatures, it gets +2/+2 and gains indestructible until end of turn instead.",
    )],
    ..oracle::SLIMY_PIPER
};
