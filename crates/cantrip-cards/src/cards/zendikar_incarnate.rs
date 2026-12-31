use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Zendikar Incarnate's power is equal to the number of lands you control." (CR 604.3, 613.4a): characteristic-defining, so it
/// applies in every zone. Only the power is set; its toughness is printed as 4.
fn power_is_lands_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.power = Some(lands::count_you_control(q, source, &|c| c.is(CardType::Land)));
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_lands_you_control,
        "Zendikar Incarnate's power is equal to the number of lands you control.",
    )
    .lost_pt(0, 4)],
    ..oracle::ZENDIKAR_INCARNATE
};
