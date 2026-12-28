use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}").and(SACRIFICE_THIS), lands::search_up_to_basic_lands_to_hand::<2>, "{2}, {T}, Sacrifice this artifact: Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle.")],
    ..oracle::ARMILLARY_SPHERE
};
