use cantrip_api::*;
use cantrip_mechanics::{fading, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature enters tapped." (CR 614.1d) with the two fade counters of fading 2 (CR 702.32a), as one enters replacement.
    enters: Some(mana::enters_tapped_with_counters::<{ CounterKind::Fade as usize }, 2>),
    abilities: &[fading::upkeep("At the beginning of your upkeep, remove a fade counter from Skyshroud Behemoth. If you can't, sacrifice it.")],
    ..oracle::SKYSHROUD_BEHEMOTH
};
