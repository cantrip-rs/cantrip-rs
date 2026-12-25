use cantrip_api::*;
use cantrip_mechanics::{effects, manifest_dread, triggers};
use cantrip_oracle as oracle;

/// "Manifest dread if this is the first time this ability has resolved this turn. Otherwise, you may turn a permanent you control
/// face up" (CR 603.12b, 701.62a, 708.8): counted over this ability's own resolutions this turn (`History::resolutions`).
fn manifest_dread_or_turn_up(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().resolutions(item) == 0 {
        return manifest_dread::controller_manifests_dread(g, item);
    }
    let permanents = g.permanents_of(item.controller);
    effects::may_turn_one_face_up(g, item, permanents, "face-down permanent")
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        manifest_dread_or_turn_up,
        "Landfall \u{2014} Whenever a land you control enters, manifest dread if this is the first time this ability has resolved this turn. Otherwise, you may turn a permanent you control face up.",
    )],
    ..oracle::ZIMONE_MYSTERY_UNRAVELER
};
