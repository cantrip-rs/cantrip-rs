use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Wilderness Elemental's power is equal to the number of nonbasic lands your opponents control." (CR 604.3, 613.4a): the lands
/// controlled by any player other than its controller, basic land cards (CR 305.6) left out. Characteristic-defining, so it holds
/// in every zone; its toughness is printed as 3.
fn power_is_nonbasic_lands_your_opponents_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    let n = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| {
            let c = q.chars(id);
            q.controller(id) != you && c.is(CardType::Land) && !c.supertypes.basic
        })
        .count();
    chars.power = Some(n as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_nonbasic_lands_your_opponents_control,
        "Wilderness Elemental's power is equal to the number of nonbasic lands your opponents control.",
    )
    .lost_pt(0, 3)],
    ..oracle::WILDERNESS_ELEMENTAL
};
