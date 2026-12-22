use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, amass Zombies 2." (CR 701.47a, 603.6a): an enters trigger with two counters.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, amass_zombies::<2>, "When this creature enters, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)")],
    ..oracle::INVADING_MANTICORE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];
