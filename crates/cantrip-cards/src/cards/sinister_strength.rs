use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

const ENCHANTED: &str = "Enchanted creature gets +3/+1 and is black.";

/// "Enchanted creature gets +3/+1 and is black." (CR 105.3, 613.1e, 613.4c): black alone, replacing its other colors.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Color, attach::attached_object, statics::is_black, ENCHANTED),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<3, 1>, ENCHANTED).continues(),
    ],
    ..oracle::SINISTER_STRENGTH
};
