use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::a_creature_attacks};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, a_creature_attacks),
        effects::gain_one_life,
        "Whenever a creature attacks, you gain 1 life.",
    )],
    ..oracle::RIGHTEOUS_CAUSE
};
