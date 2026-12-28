use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_all_tapped_creatures),
    ..oracle::GUAN_YUS_1_000_LI_MARCH
};
