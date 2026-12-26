use cantrip_api::*;
use cantrip_mechanics::kicker;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{1}{G}")),
    enters: Some(kicker::enters_with_counters::<{ CounterKind::PlusOne as usize }>),
    ..oracle::GNARLID_PACK
};
