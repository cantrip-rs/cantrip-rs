use cantrip_api::*;
use cantrip_mechanics::{lands::destroy_target_its_controller_may_fetch_basic, targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy up to one target nonbasic land. Its controller may search their library for a basic land card, put it onto the
/// battlefield tapped, then shuffle." With no target nothing happens; a land that wasn't destroyed still lets its controller search
/// (the ruling; CR 608.2b).
fn destroy_a_nonbasic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target_its_controller_may_fetch_basic(g, item, 0, true)
}

/// Flying and first strike are core keywords (CR 702.9, 702.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        destroy_a_nonbasic_land,
        "When this creature enters, destroy up to one target nonbasic land. Its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle.",
    )
    .targets(&[targets::NONBASIC_LAND.between(0, 1)])],
    ..oracle::WHITE_ORCHID_PHANTOM
};
