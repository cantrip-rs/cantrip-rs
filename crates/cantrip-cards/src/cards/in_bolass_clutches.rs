use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, targets};
use cantrip_oracle as oracle;

/// "Enchanted permanent is legendary." (CR 205.4a, 613.1d, layer 4): the supertype is added to those the permanent has.
fn becomes_legendary(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.supertypes.legendary = true;
}

/// "Enchant permanent" (CR 303.4a), "You control enchanted permanent." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as the Aura is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    statics: &[
        control_changing(attached_object, "You control enchanted permanent."),
        static_ability(Layer::Type, attached_object, becomes_legendary, "Enchanted permanent is legendary."),
    ],
    ..oracle::IN_BOLASS_CLUTCHES
};
