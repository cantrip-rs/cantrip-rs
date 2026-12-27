use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, lands, statics::{artifact_of_subtype_alone, grant_delayed_ability}, targets, tokens};
use cantrip_oracle as oracle;

const ENCHANTED: &str = "Enchanted permanent is a Treasure artifact with \"{T}, Sacrifice this artifact: Add one mana of any color,\" and it loses all other abilities.";

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::NONLAND_PERMANENT),
    statics: &[
        static_ability(Layer::Type, attached_object, artifact_of_subtype_alone::<{ lands::sub(Subtype::Treasure) }>, ENCHANTED),
        loses_all_abilities(attached_object, ENCHANTED).continues(),
        // Given after it lost the rest, so it keeps this one (CR 613.1f).
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, ENCHANTED),
    ],
    // A Treasure's own mana ability (CR 111.10a).
    delayed: tokens::TREASURE.abilities,
    ..oracle::MINIMUS_CONTAINMENT
};
