use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "you gain 2 life" (CR 119.3): the controller of this creature gains it. Enrage: CR 207.2c, 603.2c, 510.2, 113.7a.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::gain_life_amount::<2>,
        "Enrage \u{2014} Whenever this creature is dealt damage, you gain 2 life.",
    )],
    ..oracle::RAVENOUS_DAGGERTOOTH
};
