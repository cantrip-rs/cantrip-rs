use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
        Layer::Ability,
        statics::your_lands,
        statics::grant_delayed_ability,
        "Lands you control have \"{T}: Add one mana of any color.\"",
    ),
    ],
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    ..oracle::JOINER_ADEPT
};
