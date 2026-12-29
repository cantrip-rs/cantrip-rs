use cantrip_api::*;
use cantrip_mechanics::domain;
use cantrip_oracle as oracle;

/// "Domain \u{2014} Nishoba Brawler's power is equal to the number of basic land types among lands you control." (CR 604.3, 208.2a, 305.6): a characteristic-defining
/// ability, counted in every zone for its controller (its owner, when it is not on the battlefield).
fn power_is_land_types(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.power = Some(domain::count_in_layers(q, q.state().obj(source).controller) as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_land_types,
        "Domain \u{2014} Nishoba Brawler's power is equal to the number of basic land types among lands you control.",
    )
    .lost_pt(0, 3)],
    ..oracle::NISHOBA_BRAWLER
};
