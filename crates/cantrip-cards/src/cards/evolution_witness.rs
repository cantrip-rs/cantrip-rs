use cantrip_api::*;
use cantrip_mechanics::triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS;
use cantrip_mechanics::{adapt, effects, targets};
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on this creature, return target permanent card from your graveyard to your hand."
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{G}"), adapt::adapt_this::<2>, "{1}{G}: Adapt 2."),
        triggered(
            PLUS_ONE_COUNTERS_PUT_ON_THIS,
            effects::return_first_target_to_hand,
            "Whenever one or more +1/+1 counters are put on this creature, return target permanent card from your graveyard to your hand.",
        )
        .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::EVOLUTION_WITNESS
};
