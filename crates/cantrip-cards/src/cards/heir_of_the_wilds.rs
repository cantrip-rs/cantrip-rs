use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// Deathtouch is printed. The ferocious "if" is an intervening one (CR 603.4): asked as it attacks and again as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_gets::<1, 1>,
        "Ferocious \u{2014} Whenever this creature attacks, if you control a creature with power 4 or greater, this creature gets +1/+1 until end of turn.",
    )
    .condition(ferocious::you_control_asked)],
    ..oracle::HEIR_OF_THE_WILDS
};
