use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// First strike comes from the Oracle keywords (CR 702.7). The permission is to cast, for the card's own costs and at the time its
/// type allows, so a sorcery waits for a main phase with an empty stack (the rulings).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::exile_first_target_and_may_cast_it_this_turn,
        "When this creature enters, exile target instant or sorcery card from an opponent's graveyard. You may cast it this turn, and mana of any type can be spent to cast that spell. If that spell would be put into a graveyard, exile it instead.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_CARD_IN_AN_OPPONENTS_GRAVEYARD])],
    ..oracle::DIRE_FLEET_DAREDEVIL
};
