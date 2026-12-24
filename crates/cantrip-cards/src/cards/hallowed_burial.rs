use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::put_all_creatures_on_the_bottom),
    ..oracle::HALLOWED_BURIAL
};
