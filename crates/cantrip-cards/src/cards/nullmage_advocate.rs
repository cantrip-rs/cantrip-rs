use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::return_first_two_targets_to_hand_and_destroy_the_third,
        "{T}: Return two target cards from an opponent's graveyard to their hand. Destroy target artifact or enchantment.",
    )
    .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD, targets::ANOTHER_CARD_IN_THE_SAME_GRAVEYARD, targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::NULLMAGE_ADVOCATE
};
