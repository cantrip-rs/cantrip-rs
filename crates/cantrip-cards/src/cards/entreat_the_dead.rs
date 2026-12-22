use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return X target creature cards from your graveyard to the battlefield." (CR 115.1, 608.2b): the legal targets chosen as the
/// spell was cast, X of them, returned together under the caster's control (CR 400.7: a card no longer there is left alone).
/// Miracle {X}{B}{B} (CR 702.94a) is the core's, with X chosen as it is cast.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.counted()], effects::return_targets_to_battlefield),
    miracle: Some(mana("{X}{B}{B}")),
    ..oracle::ENTREAT_THE_DEAD
};
