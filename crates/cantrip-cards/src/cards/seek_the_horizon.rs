use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], lands::search_up_to_basic_lands_to_hand::<3>),
    ..oracle::SEEK_THE_HORIZON
};
