use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment};
use cantrip_oracle as oracle;

/// "1 plus twice the number of age counters on it" (CR 604.3, 613.4a), counted each time the layer is.
fn one_plus_twice_its_age_counters(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = 1 + 2 * q.state().obj(source).counters(CounterKind::Age);
    chars.power = Some(n);
    chars.toughness = Some(n);
}

pub static CARD: CardDef = CardDef {
    power: Some(1),
    toughness: Some(1),
    abilities: &[cumulative_upkeep!(
            Payment::Mana(mana("{2}")),
            "Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay {2} for each age counter on it.)"
        )],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        one_plus_twice_its_age_counters,
        "Mwonvuli Ooze's power and toughness are each equal to 1 plus twice the number of age counters on it.",
    )],
    ..oracle::MWONVULI_OOZE
};
