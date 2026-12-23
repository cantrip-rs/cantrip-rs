use cantrip_api::*;
use cantrip_mechanics::mana::{enchanted_lands_controller_adds_two_in_any_combination, enchanted_permanent_tapped_for_mana};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[triggered(
        when(EventMask::TAPPED, enchanted_permanent_tapped_for_mana),
        enchanted_lands_controller_adds_two_in_any_combination,
        "Whenever enchanted land is tapped for mana, its controller adds an additional two mana in any combination of colors.",
    )
    .mana_ability(TriggeredMana::AnyCombination(2))],
    ..oracle::DAWNS_REFLECTION
};
