use cantrip_api::*;
use cantrip_mechanics::populate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], populate::populate),
    ..oracle::WAKE_THE_REFLECTIONS
};
