use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, amass Zombies 2." (CR 701.47a, 603.10a): a leaves-the-battlefield ability, so it amasses as the
/// Herald dies, for the controller it had.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, amass_zombies::<2>, "When this creature dies, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)")],
    ..oracle::HERALD_OF_THE_DREADHORDE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];
