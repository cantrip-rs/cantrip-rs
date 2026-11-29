use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_mechanics::statics::itself;
use cantrip_mechanics::vivid;
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each color among permanents you control" (CR 613.4c, 105.2): the colors, as the layers make
/// them, of the permanents its controller controls - itself among them, so usually green and white at least (its ruling) -
/// each color once however many permanents have it, colorless none, so at most +5/+5. Read again whenever the layers are.
fn plus_one_per_color_among_your_permanents(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let colors = vivid::colors_in_layers(q, q.controller(source)).iter().count() as i32;
    chars.power = chars.power.map(|power| power + colors);
    chars.toughness = chars.toughness.map(|toughness| toughness + colors);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, itself, plus_one_per_color_among_your_permanents, "This creature gets +1/+1 for each color among permanents you control.")],
    abilities: &[mana_ability(TAP, add_by(mana::add_one_of_each_color_among_your_permanents), "{T}: For each color among permanents you control, add one mana of that color.")],
    ..oracle::FAEBURROW_ELDER
};
