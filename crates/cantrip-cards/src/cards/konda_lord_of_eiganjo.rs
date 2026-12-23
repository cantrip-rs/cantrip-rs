use cantrip_api::*;
use cantrip_mechanics::bushido;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bushido::trigger::<5>("Bushido 5 (Whenever this creature blocks or becomes blocked, it gets +5/+5 until end of turn.)")],
    ..oracle::KONDA_LORD_OF_EIGANJO
};
