use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

/// "When this Aura enters, suspect enchanted creature" (CR 701.60a): `attach::suspect_enchanted_creature`, shared with Convenient
/// Target. "Enchanted creature gets +2/+2 and is goaded" (CR 701.15): the goader is this Aura's controller (CR 701.15b), read
/// through `attach::attached_to_it`.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::THIS_ENTERS, attach::suspect_enchanted_creature, "When this Aura enters, suspect enchanted creature.")],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<2, 2>, "Enchanted creature gets +2/+2.")],
    goads: &[attach::attached_to_it],
    ..oracle::INCRIMINATING_IMPETUS
};
