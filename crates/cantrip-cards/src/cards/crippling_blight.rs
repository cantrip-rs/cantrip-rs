use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets -1/-1 and can't block" (CR 613.4c, 509.1b): no "has", so "can't block" is a rule of the Aura's.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<-1, -1>, "Enchanted creature gets -1/-1.")],
    block_rules: &[attach::enchanted_creature_cant_block],
    ..oracle::CRIPPLING_BLIGHT
};
