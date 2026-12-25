use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::you_skip_your_next_turns::<2>, "When this creature enters, you skip your next two turns.")],
    ..oracle::EATER_OF_DAYS
};
