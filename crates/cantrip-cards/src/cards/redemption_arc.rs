use cantrip_api::*;
use cantrip_mechanics::{attach::{self, exile_enchanted_creature}, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has indestructible and is goaded." (CR 701.15a): the Aura's own goad, read by `attach::attached_to_it`
/// (the creature it is attached to), with the goader the Aura's controller (CR 701.15b).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(cost("{1}{W}"), exile_enchanted_creature, "{1}{W}: Exile enchanted creature.")],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::have_indestructible,
        "Enchanted creature has indestructible.",
    )],
    goads: &[attach::attached_to_it],
    ..oracle::REDEMPTION_ARC
};
