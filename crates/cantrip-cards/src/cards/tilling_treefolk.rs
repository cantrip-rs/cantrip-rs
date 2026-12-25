use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

static MAY_RETURN_LANDS: Question = Question::new("ReturnToHand", "return the target land cards to your hand?", "", "Return them", "Leave them");

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::may_return_each_target_to_hand(g, item, &MAY_RETURN_LANDS),
        "When this creature enters, you may return up to two target land cards from your graveyard to your hand.",
    )
    .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD.between(0, 2)])],
    ..oracle::TILLING_TREEFOLK
};
