use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+1 and gains flying until end of turn." (CR 611.2a): the pump and the keyword are one effect on the
/// target as the Adventure resolves (`effects::target_creature_gets_and_gains_flying`). The Adventure is then exiled (CR 716.3d).
pub static GIFT_OF_THE_FAE: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_flying::<2, 1>),
    ..oracle::GIFT_OF_THE_FAE
};

/// Flying (CR 702.9) is a keyword from the content JSON, so this creature has no ability of its own. It can be cast from hand, or
/// from exile after its Adventure resolves (CR 716.3d).
pub static CARD: CardDef = CardDef {
    adventure: Some(&GIFT_OF_THE_FAE),
    ..oracle::FAERIE_GUIDEMOTHER
};

pub static EXTRA: &[&CardDef] = &[&GIFT_OF_THE_FAE];
