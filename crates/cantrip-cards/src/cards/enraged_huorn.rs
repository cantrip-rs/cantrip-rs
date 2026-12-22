use cantrip_api::*;
use cantrip_mechanics::the_ring;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, the_ring::the_ring_tempts_you, "When this creature enters, the Ring tempts you."),
    ],
    ..oracle::ENRAGED_HUORN
};
