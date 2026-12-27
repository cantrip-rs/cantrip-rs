use cantrip_api::*;
use cantrip_mechanics::{effects, attach, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

/// "When this Aura enters, you get {E}{E} (two energy counters)." (CR 603.6a, 107.14) and "Enchanted creature gets -4/-0." (CR 613.4c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::you_get_energy::<2>,
        "When this Aura enters, you get {E}{E} (two energy counters).",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        plus_pt::<-4, 0>,
        "Enchanted creature gets -4/-0.",
    )],
    enchant: Some(targets::CREATURE_OR_VEHICLE),
    ..oracle::AETHER_MELTDOWN
};
