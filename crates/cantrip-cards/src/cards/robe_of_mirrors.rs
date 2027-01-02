use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 702.5a). "Enchanted creature has shroud." (CR 702.18a, 613.1f)
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_shroud, "Enchanted creature has shroud.")],
    enchant: Some(targets::CREATURE),
    ..oracle::ROBE_OF_MIRRORS
};
