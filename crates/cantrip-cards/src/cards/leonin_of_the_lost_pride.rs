use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, exile target card from an opponent's graveyard" (CR 701.13a, 603.10a): only the opponents' graveyards
/// are candidates, and any card type is.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::exile_first_target,
        "When this creature dies, exile target card from an opponent's graveyard.",
    )
    .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD])],
    ..oracle::LEONIN_OF_THE_LOST_PRIDE
};
