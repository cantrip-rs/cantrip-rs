use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, domain, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+1 for each basic land type among lands you control" (CR 305.6, 613.4c, layer 7c), counted for this permanent's
/// controller as the earlier layers leave the lands.
fn plus_one_plus_one_for_each_basic_land_type(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = domain::count_in_layers(q, q.controller(source)) as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Enchant creature. Domain \u{2014} Enchanted creature gets +1/+1 for each basic land type among lands you control." (CR 303.4, 305.6, 613.4c).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_plus_one_for_each_basic_land_type,
        "Domain \u{2014} Enchanted creature gets +1/+1 for each basic land type among lands you control.",
    )],
    ..oracle::STRENGTH_OF_UNITY
};
