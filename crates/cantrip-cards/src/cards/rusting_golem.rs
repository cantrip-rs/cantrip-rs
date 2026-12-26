use cantrip_api::*;
use cantrip_mechanics::fading;
use cantrip_oracle as oracle;

/// "Rusting Golem's power and toughness are each equal to the number of fade counters on it" (CR 604.3, 613.4a): counted from its
/// own counters each time the layer is applied, so a fade counter taken off at once changes it. At none it is 0/0 and dies (CR 704.5f).
fn fade_counters_on_it(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = q.state().obj(source).counters(CounterKind::Fade).max(0);
    chars.power = Some(n);
    chars.toughness = Some(n);
}

pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<5>),
    abilities: &[fading::upkeep("At the beginning of your upkeep, remove a fade counter from Rusting Golem. If you can't, sacrifice it.")],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        fade_counters_on_it,
        "Rusting Golem's power and toughness are each equal to the number of fade counters on it.",
    )
    .lost_pt(0, 0)],
    ..oracle::RUSTING_GOLEM
};
