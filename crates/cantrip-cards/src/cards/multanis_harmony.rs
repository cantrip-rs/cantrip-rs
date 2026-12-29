use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Enchant creature." "Enchanted creature has \"{T}: Add one mana of any color.\"" (CR 613.1f, 303.4)
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    statics: &[static_ability(Layer::Ability, attached_object, cantrip_mechanics::statics::grant_delayed_ability, "Enchanted creature has \"{T}: Add one mana of any color.\"")],
    ..oracle::MULTANIS_HARMONY
};
