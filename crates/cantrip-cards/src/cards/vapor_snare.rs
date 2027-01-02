use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this Aura unless you return a land you control to its owner's hand." (CR 118.12a, 701.21a):
/// the Aura's controller pays by returning a land they control to its owner's hand; if they do not, the Aura is sacrificed.
fn sacrifice_this_unless_you_return_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, Cost::return_to_hand(1, targets::filters::land))
}

/// "Enchant creature" (CR 303.4a) and "You control enchanted creature." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as it is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_this_unless_you_return_a_land,
        "At the beginning of your upkeep, sacrifice this Aura unless you return a land you control to its owner's hand.",
    )],
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::VAPOR_SNARE
};
