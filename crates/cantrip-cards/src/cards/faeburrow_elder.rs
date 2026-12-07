use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_mechanics::statics::itself;
use cantrip_mechanics::vivid::plus_one_per_color_among_your_permanents;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, itself, plus_one_per_color_among_your_permanents, "This creature gets +1/+1 for each color among permanents you control.")],
    abilities: &[mana_ability(TAP, add_by(mana::add_one_of_each_color_among_your_permanents), "{T}: For each color among permanents you control, add one mana of that color.")],
    ..oracle::FAEBURROW_ELDER
};
