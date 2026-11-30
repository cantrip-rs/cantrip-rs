use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Return target creature card from your graveyard to the battlefield."
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_battlefield),
    // "Flashback—Sacrifice three creatures." (CR 702.34a)
    ways: &[flashback::way(Cost::sacrifice(3, targets::filters::creature), "Flashback—Sacrifice three creatures")],
    ..oracle::DREAD_RETURN
};
