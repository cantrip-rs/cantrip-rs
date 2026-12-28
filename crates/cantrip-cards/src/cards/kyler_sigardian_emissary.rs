use cantrip_api::*;
use cantrip_mechanics::statics::other_of_subtype_you_control;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "+1/+1 for each counter on Kyler" (CR 613.4c, 122.1): counters of every kind (the ruling, 2021-09-24), as they stand.
fn plus_one_for_each_counter_on_kyler(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let kyler = q.state().obj(source);
    let n: i32 = CounterKind::ALL.iter().map(|&kind| kyler.counters(kind)).sum();
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Human) }>),
        effects::plus_one_counter_on_this,
        "Whenever another Human you control enters, put a +1/+1 counter on Kyler.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Human) }>,
        plus_one_for_each_counter_on_kyler,
        "Other Humans you control get +1/+1 for each counter on Kyler.",
    )],
    ..oracle::KYLER_SIGARDIAN_EMISSARY
};
