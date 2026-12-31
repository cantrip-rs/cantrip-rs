use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Wintermoor Commander's toughness is equal to the number of Knights you control." (CR 604.3, 613.4b): a characteristic-defining
/// ability in layer 7a, so the toughness is set by the count of Knights, Wintermoor Commander itself among them.
fn wintermoor_toughness_apply(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let knight = q.words(source).subtype(Subtype::Knight);
    chars.toughness = Some(lands::count_you_control(q, source, &|c| c.has_subtype(knight)));
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        wintermoor_toughness_apply,
        "Wintermoor Commander's toughness is equal to the number of Knights you control.",
    )],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::target_creature_gains_indestructible,
        "Whenever this creature attacks, another target Knight you control gains indestructible until end of turn.",
    )
    .targets(&[target(targets::another_permanent_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>)])],
    ..oracle::WINTERMOOR_COMMANDER
};
