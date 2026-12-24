use cantrip_api::*;
use cantrip_mechanics::{effects, opening_hand, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    opening_reveal: Some(opening_hand::at_the_first_upkeep),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::may_cast_first_target(g, item, Some(ManaCost::ZERO), false, ExileInstead::Never),
        "When this creature enters, you may cast target instant or sorcery card from an opponent's graveyard without paying its mana cost.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_CARD_IN_AN_OPPONENTS_GRAVEYARD])],
    delayed: &[delayed_trigger(effects::each_opponent_mills::<7>, "at the beginning of the first upkeep, each opponent mills seven cards.")],
    ..oracle::CHANCELLOR_OF_THE_SPIRES
};
