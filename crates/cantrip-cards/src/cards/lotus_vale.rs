use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(lands::enters_if_you_sacrifice_two_untapped_lands),
    abilities: &[mana_ability(TAP, add_any_color(3), "{T}: Add three mana of any one color.")],
    ..oracle::LOTUS_VALE
};
