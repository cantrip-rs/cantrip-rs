use cantrip_api::*;
use cantrip_mechanics::{effects, protection, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target Goblin" (CR 115.1, 205.3m): a permanent with the creature type Goblin, whoever controls it.
fn goblin(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Goblin])
}

/// "Protection from red" (CR 702.16a) and "When Tivadar enters, destroy target Goblin." (CR 603.6a, 701.8a). First strike is a core
/// keyword.
pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Red as u8 }>("Protection from red")],
    abilities: &[
        triggered(THIS_ENTERS, effects::destroy_first_target, "When Tivadar enters, destroy target Goblin.").targets(&[target(goblin)])
    ],
    ..oracle::TIVADAR_OF_THORN
};
