use cantrip_api::*;
use cantrip_mechanics::mana::{enchanted_lands_controller_adds_one_mana_of_any_color, enchanted_permanent_tapped_for_mana};
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[
        triggered(THIS_ENTERS, effects::gain_life_amount::<2>, "When this Aura enters, you gain 2 life."),
        triggered(
            when(EventMask::TAPPED, enchanted_permanent_tapped_for_mana),
            enchanted_lands_controller_adds_one_mana_of_any_color,
            "Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any color.",
        )
        .mana_ability(TriggeredMana::OneOfAnyColor),
    ],
    ..oracle::VERDANT_HAVEN
};
