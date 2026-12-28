use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], lands::search_for_up_to_two_forests_tapped),
    ..oracle::RANGERS_PATH
};
