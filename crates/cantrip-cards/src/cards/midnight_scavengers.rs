use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Melds with Graf Rats into Chittering Host (CR 713.1a): the content's `meld`, which Graf Rats's ability carries out.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_return_first_target_to_hand,
        "When this creature enters, you may return target creature card with mana value 3 or less from your graveyard to your hand.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD])],
    meld: Some(Meld { with: "Graf Rats", into: &super::graf_rats::CHITTERING_HOST }),
    ..oracle::MIDNIGHT_SCAVENGERS
};
