use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| hand::may_put_onto_battlefield(g, item.controller, item.object, targets::is_permanent_card).map(|_| ()),
        "At the beginning of your upkeep, you may put a permanent card from your hand onto the battlefield.",
    )],
    ..oracle::LEYLINE_SURGE
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_each_target_to_hand,
        "When this Siege enters, return up to three target permanent cards from your graveyard to your hand.",
    )
    .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD.between(0, 3)])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_SHANDALAR
};
