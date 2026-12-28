use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, lands, statics::{artifact_of_subtype_alone, loses_all_abilities_and_has_a_delayed_one}, targets, tokens};
use cantrip_oracle as oracle;

const ENCHANTED: &str = "Enchanted permanent is a Treasure artifact with \"{T}, Sacrifice this artifact: Add one mana of any color,\" and it loses all other abilities.";

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::NONLAND_PERMANENT),
    statics: &[
        static_ability(Layer::Type, attached_object, artifact_of_subtype_alone::<{ lands::sub(Subtype::Treasure) }>, ENCHANTED),
        loses_all_abilities_and_has_a_delayed_one(attached_object, ENCHANTED).continues(),
    ],
    // A Treasure's own mana ability (CR 111.10a).
    delayed: tokens::TREASURE.abilities,
    ..oracle::MINIMUS_CONTAINMENT
};
