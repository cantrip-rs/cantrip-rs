use cantrip_api::*;
use cantrip_mechanics::bushido;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bushido::trigger::<2>("Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)")],
    ..oracle::INNER_CHAMBER_GUARD
};
