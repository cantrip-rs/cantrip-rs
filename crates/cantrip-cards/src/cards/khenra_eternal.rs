use cantrip_api::*;
use cantrip_mechanics::afflict;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[afflict::trigger::<1>("Afflict 1 (Whenever this creature becomes blocked, defending player loses 1 life.)")],
    ..oracle::KHENRA_ETERNAL
};
