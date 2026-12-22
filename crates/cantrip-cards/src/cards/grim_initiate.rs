use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, amass Zombies 1." (CR 701.47a, 603.10a): a leaves-the-battlefield ability, so it amasses as the Initiate
/// dies, for the controller it had.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, amass_zombies::<1>, "When this creature dies, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)")],
    ..oracle::GRIM_INITIATE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];
