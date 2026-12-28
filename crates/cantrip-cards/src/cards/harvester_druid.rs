use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color that a land you control could produce.").colors_from(mana::your_land_colors)],
    ..oracle::HARVESTER_DRUID
};
