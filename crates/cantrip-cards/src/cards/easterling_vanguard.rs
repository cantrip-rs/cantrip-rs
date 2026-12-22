use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, amass Orcs 1." (CR 701.47a, 603.10a): a leaves-the-battlefield ability, so it still triggers as the
/// Vanguard dies, amassing for the controller it had.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, amass_orcs::<1>, "When this creature dies, amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)")],
    ..oracle::EASTERLING_VANGUARD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];
