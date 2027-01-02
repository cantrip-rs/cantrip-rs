use cantrip_api::*;
use cantrip_mechanics::{commander, statics};
use cantrip_oracle as oracle;

/// "+1/+1 for each time you've cast your commander from the command zone this game" (CR 613.4c, 903.8): "you" is this enchantment's
/// controller now, and the number grows as soon as the commander is cast.
fn plus_one_for_each_commander_cast(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let casts = commander::casts_of_your_commander(view.state(), view.history(), view.controller(source)) as i32;
    chars.power = chars.power.map(|power| power + casts);
    chars.toughness = chars.toughness.map(|toughness| toughness + casts);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_creatures,
        plus_one_for_each_commander_cast,
        "Creatures you control get +1/+1 for each time you've cast your commander from the command zone this game.",
    )],
    ..oracle::COMMANDERS_INSIGNIA
};
