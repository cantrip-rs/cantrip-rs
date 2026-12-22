use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::mana::{enchanted_lands_controller_adds_one_mana_of_any_color, enchanted_permanent_tapped_for_mana};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Enchanted land is snow" (CR 205.4b, 613.1d): the snow supertype beside whatever the land already is.
fn enchanted_land_is_snow(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.supertypes.snow = true;
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    statics: &[static_ability(Layer::Type, attached_object, enchanted_land_is_snow, "Enchanted land is snow.")],
    abilities: &[triggered(
        when(EventMask::TAPPED, enchanted_permanent_tapped_for_mana),
        enchanted_lands_controller_adds_one_mana_of_any_color,
        "Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any color.",
    )
    .mana_ability(TriggeredMana::OneOfAnyColor)],
    ..oracle::GLITTERING_FROST
};
