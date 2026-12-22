use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "create a 1/1 green Saproling creature token" (CR 111.1): the controller of this creature creates it. Enrage: CR 207.2c,
/// 603.2c, 510.2, 113.7a.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        tokens::create_a_saproling,
        "Enrage \u{2014} Whenever this creature is dealt damage, create a 1/1 green Saproling creature token.",
    )],
    ..oracle::OVERGROWN_ARMASAUR
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
