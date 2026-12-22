use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, amass Orcs 2." (CR 701.47a, 603.6a): an enters trigger; the Army it amasses is an Orc too.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, amass_orcs::<2>, "When this creature enters, amass Orcs 2. (Put two +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)")],
    ..oracle::DUNLAND_CREBAIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];
