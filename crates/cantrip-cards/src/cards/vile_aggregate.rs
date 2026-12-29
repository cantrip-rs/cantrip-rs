use cantrip_api::*;
use cantrip_mechanics::{devoid, ingest, lands};
use cantrip_oracle as oracle;

/// "Vile Aggregate's power is equal to the number of colorless creatures you control" (CR 604.3, 105.2c, layer 7a): itself among them
/// while it is one, each creature's colors as layer 5 left them. It works in every zone (CR 604.3a).
fn power_is_colorless_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.power = Some(lands::count_you_control(q, source, &|c| c.is(CardType::Creature) && c.colors.is_empty()));
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ingest::TRIGGER],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_colorless_creatures_you_control,
        "Vile Aggregate's power is equal to the number of colorless creatures you control.",
    )
    .lost_pt(0, 5)],
    ..oracle::VILE_AGGREGATE
};
