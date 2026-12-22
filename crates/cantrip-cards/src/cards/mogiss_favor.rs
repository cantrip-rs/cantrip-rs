use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, escape, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, -1>, "Enchanted creature gets +2/-1.")],
    // "Escape—{2}{B}, Exile two other cards from your graveyard." The card itself is not one of the two (CR 702.138a).
    ways: &[escape::way(mana("{2}{B}"), 2, "Escape—{2}{B}, Exile two other cards from your graveyard.")],
    ..oracle::MOGISS_FAVOR
};
