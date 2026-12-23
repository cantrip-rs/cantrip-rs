use cantrip_api::*;
use cantrip_mechanics::bushido;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)")],
    ..oracle::SILVERSTORM_SAMURAI
};
