use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Wintermoor Commander's toughness is equal to the number of Knights you control." (CR 604.3, 613.4a): in every zone, the
/// permanents its controller (off the battlefield, its owner) controls that have the Knight type, read through its words (CR 612).
fn toughness_is_your_knights(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let knight = q.words(source).subtype(Subtype::Knight);
    chars.toughness = Some(lands::count_you_control(q, source, &|c| c.has_subtype(knight)));
}

pub static CARD: CardDef = CardDef {
    power: Some(2),
    toughness: Some(0),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        toughness_is_your_knights,
        "Wintermoor Commander's toughness is equal to the number of Knights you control.",
    )
    .lost_pt(2, 0)],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::target_creature_gains_indestructible,
        "Whenever this creature attacks, another target Knight you control gains indestructible until end of turn.",
    )
    .targets(&[target(targets::another_permanent_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>)])],
    ..oracle::WINTERMOOR_COMMANDER
};
