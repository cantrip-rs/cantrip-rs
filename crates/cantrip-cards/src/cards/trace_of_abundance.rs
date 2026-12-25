use cantrip_api::*;
use cantrip_mechanics::{attach, mana, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_shroud, "Enchanted land has shroud.")],
    abilities: &[triggered(
        when(EventMask::TAPPED, mana::enchanted_permanent_tapped_for_mana),
        mana::enchanted_lands_controller_adds_one_mana_of_any_color,
        "Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any color.",
    )
    .mana_ability(TriggeredMana::OneOfAnyColor)],
    enchant: Some(targets::LAND),
    ..oracle::TRACE_OF_ABUNDANCE
};
