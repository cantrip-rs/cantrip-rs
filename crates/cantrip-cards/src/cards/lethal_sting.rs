use cantrip_api::*;
use cantrip_mechanics::{blight, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target),
    // "As an additional cost to cast this spell, put a -1/-1 counter on a creature you control" (CR 118.8, 601.2h): the payment blight 1
    // is (CR 701.68a), though this card does not say blight. No creature that can have the counter, no cast.
    additional_cost: Some(blight::cost(1)),
    ..oracle::LETHAL_STING
};
