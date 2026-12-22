use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on target creature." (CR 122.1): two counters on the target as the Adventure resolves
/// (`effects::plus_one_counters_on_target`); with no legal target chosen nothing happens. The Adventure is then exiled (CR 716.3d).
pub static OAKEN_BOON: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::plus_one_counters_on_target::<2>),
    ..oracle::OAKEN_BOON
};

/// A 6/5 with no abilities: its characteristics come from the content JSON. It can be cast from hand, or from exile after Oaken
/// Boon resolves (CR 716.3d).
pub static CARD: CardDef = CardDef {
    adventure: Some(&OAKEN_BOON),
    ..oracle::TUINVALE_TREEFOLK
};

pub static EXTRA: &[&CardDef] = &[&OAKEN_BOON];
