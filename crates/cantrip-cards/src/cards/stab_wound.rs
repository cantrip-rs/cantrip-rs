use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::plus_pt, targets, triggers::ENCHANTED_PERMANENTS_CONTROLLERS_UPKEEP};
use cantrip_oracle as oracle;

/// "Enchanted creature gets -2/-2." (CR 613.4c). "At the beginning of the upkeep of enchanted creature's controller, that
/// player loses 2 life." (CR 503.1a): that player is the creature's controller, not this Aura's.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        ENCHANTED_PERMANENTS_CONTROLLERS_UPKEEP,
        effects::that_player_loses_life::<2>,
        "At the beginning of the upkeep of enchanted creature's controller, that player loses 2 life.",
    )],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<-2, -2>, "Enchanted creature gets -2/-2.")],
    ..oracle::STAB_WOUND
};
