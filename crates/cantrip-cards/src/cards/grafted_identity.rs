use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice a creature." (CR 118.8, 601.2b, 701.21a): paid as the spell is cast, from a
/// creature its caster controls.
///
/// "Enchant creature" (CR 303.4a) and "You control enchanted creature." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as it is attached. "Enchanted creature gets +1/+1." (CR 613.4c, layer 7c), for as long as it is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    additional_cost: Some(sacrifice(1, targets::filters::creature)),
    statics: &[
        control_changing(attached_object, "You control enchanted creature."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1."),
    ],
    ..oracle::GRAFTED_IDENTITY
};
