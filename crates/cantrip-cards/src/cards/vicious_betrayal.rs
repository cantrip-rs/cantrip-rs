use cantrip_api::*;
use cantrip_mechanics::targets::filters::creature;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, sacrifice any number of creatures": how many is announced, none allowed, and which ones
    // chosen as it is paid (CR 601.2b, 601.2h). "+2/+2 for each creature sacrificed this way" is twice that number.
    additional_cost: Some(measured(&pay::chosen::SACRIFICE, creature)),
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_x_times::<2, 2>),
    ..oracle::VICIOUS_BETRAYAL
};
