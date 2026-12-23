use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, effects::this_gets::<3, 0>, "Whenever this creature attacks, it gets +3/+0 until end of turn."),
        triggered(triggers::THIS_BLOCKS, effects::this_gets::<0, 3>, "Whenever this creature blocks, it gets +0/+3 until end of turn."),
    ],
    ..oracle::FORTRESS_CYCLOPS
};
