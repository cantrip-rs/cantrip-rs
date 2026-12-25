use cantrip_api::*;
use cantrip_mechanics::{graft::graft, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // This land enters tapped (CR 614.1d) and, for graft 1, with a +1/+1 counter on it (CR 614.1c, 702.58a).
    enters: Some(mana::enters_tapped_with_counters::<{ CounterKind::PlusOne as usize }, 1>),
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        graft("Graft 1 (This land enters with a +1/+1 counter on it. Whenever a creature enters, you may move a +1/+1 counter from this land onto it.)"),
    ],
    ..oracle::LLANOWAR_REBORN
};
