use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a historic spell, return target creature card with mana value 3 or less from your graveyard to the
/// battlefield." (CR 603.2, 115.1, 202.3e, 110.2a). Teshar is on the stack while it is cast, so it never triggers for
/// itself. Flying is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::HISTORIC_SPELL_YOU_CAST,
        effects::return_first_target_to_battlefield,
        "Whenever you cast a historic spell, return target creature card with mana value 3 or less from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::TESHAR_ANCESTORS_APOSTLE
};
