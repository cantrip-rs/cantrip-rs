use cantrip_api::*;
use cantrip_mechanics::{adapt, modified, statics};
use cantrip_oracle as oracle;

/// "Modified creatures you control" (CR 700.9, 613.1f): a creature you control that is modified as the layers make it, by
/// counters, Equipment or Auras. Judged in layer 6, so what the earlier layers made it counts.
fn modified_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && modified::is_modified_in_layers(q, affected)
}

pub static CARD: CardDef = CardDef {
    labels: &["Trample"],
    statics: &[static_ability(
        Layer::Ability,
        modified_creatures_you_control,
        statics::have_trample,
        "Modified creatures you control have trample.",
    )],
    abilities: &[ability(cost("{2}{G}"), adapt::adapt_this::<2>, "{2}{G}: Adapt 2.")],
    ..oracle::TEMPERAMENTAL_OOZEWAGG
};
