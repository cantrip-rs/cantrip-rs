use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn." (CR 611.2a): one pump on the target as the Adventure resolves
/// (`effects::target_creature_gets`). The Adventure is then exiled (CR 716.3d).
pub static SHIELDS_MIGHT: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<2, 2>),
    ..oracle::SHIELDS_MIGHT
};

/// A 3/2 with no abilities: its characteristics come from the content JSON. It can be cast from hand, or from exile after
/// Shield's Might resolves (CR 716.3d).
pub static CARD: CardDef = CardDef {
    adventure: Some(&SHIELDS_MIGHT),
    ..oracle::GARENBRIG_CARVER
};

pub static EXTRA: &[&CardDef] = &[&SHIELDS_MIGHT];
