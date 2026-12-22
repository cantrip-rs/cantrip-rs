use cantrip_api::*;
use cantrip_mechanics::statics::{enchanted_creatures_you_control, have_shroud, other_enchantments_you_control};
use cantrip_oracle as oracle;

/// "Other enchantments you control have shroud." and "Enchanted creatures you control have shroud." Two static abilities (CR 604.1)
/// in layer 6 (CR 613.1f, 702.18), for as long as Greater Auramancy is on the battlefield (CR 611.3b). The source is not an "other"
/// enchantment, so it can still be targeted; an Aura attached to a creature you control gives that creature shroud too.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            other_enchantments_you_control,
            have_shroud,
            "Other enchantments you control have shroud. (A permanent with shroud can't be the target of spells or abilities.)",
        ),
        static_ability(Layer::Ability, enchanted_creatures_you_control, have_shroud, "Enchanted creatures you control have shroud."),
    ],
    ..oracle::GREATER_AURAMANCY
};
