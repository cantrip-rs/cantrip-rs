use cantrip_api::*;
use cantrip_mechanics::kicker;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{G}")),
    enters: Some(kicker::enters_with_plus_one_counters_if_kicked::<4>),
    ..oracle::CRAGPLATE_BALOTH
};
