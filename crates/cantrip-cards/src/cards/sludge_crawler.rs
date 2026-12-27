use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, ingest};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        ingest::TRIGGER,
        ability(cost("{2}"), effects::this_gets::<1, 1>, "{2}: This creature gets +1/+1 until end of turn."),
    ],
    ..oracle::SLUDGE_CRAWLER
};
