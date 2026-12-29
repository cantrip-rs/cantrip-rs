use cantrip_api::*;
use cantrip_mechanics::{domain, statics::itself};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each basic land type among lands you control" (CR 305.6, 613.4c, layer 7c), counted for this permanent's
/// controller as the earlier layers leave the lands.
fn plus_one_plus_one_for_each_basic_land_type(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = domain::count_in_layers(q, q.controller(source)) as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Domain \u{2014} This creature gets +1/+1 for each basic land type among lands you control." (CR 305.6, 613.4c).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_one_plus_one_for_each_basic_land_type,
        "Domain \u{2014} This creature gets +1/+1 for each basic land type among lands you control.",
    )],
    ..oracle::WAYFARING_GIANT
};
