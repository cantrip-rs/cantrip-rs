use cantrip_api::*;
use cantrip_mechanics::modified::is_modified_in_layers;
use cantrip_mechanics::statics::{have_lifelink, your_creatures};
use cantrip_mechanics::outlast;
use cantrip_oracle as oracle;

/// "Modified creatures you control have lifelink" (CR 700.9, 613.1f, 702.15): each creature its controller controls that is
/// modified as the earlier layers left it - a counter, an Equipment (whoever controls it) or an Aura its controller controls.
fn modified_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && is_modified_in_layers(q, affected)
}

pub static CARD: CardDef = CardDef {
    abilities: &[outlast::ability("{W}", "Outlast {W} ({W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)")],
    statics: &[static_ability(
        Layer::Ability,
        modified_creatures_you_control,
        have_lifelink,
        "Modified creatures you control have lifelink. (Equipment, Auras you control, and counters are modifications.)",
    )],
    ..oracle::ENVOY_OF_THE_ANCESTORS
};
