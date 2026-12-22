use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, amass Zombies 1." (CR 701.47a, 603.6a): an enters trigger, so the Eternal's flying is unaffected.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, amass_zombies::<1>, "When this creature enters, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)")],
    ..oracle::AVEN_ETERNAL
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];
