use cantrip_api::*;
use cantrip_mechanics::{lands, statics::itself};
use cantrip_oracle as oracle;

/// "This creature gets +10/+10 as long as you control ten or more lands." (CR 613.4c): a static ability of the battlefield only,
/// counted with the lands its controller controls as the layer applies.
fn plus_ten_as_long_as_you_control_ten_lands(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if lands::count_you_control(q, source, &|c| c.is(CardType::Land)) >= 10 {
        chars.power = chars.power.map(|v| v + 10);
        chars.toughness = chars.toughness.map(|v| v + 10);
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_ten_as_long_as_you_control_ten_lands,
        "This creature gets +10/+10 as long as you control ten or more lands.",
    )],
    ..oracle::CRASH_OF_RHINO_BEETLES
};
