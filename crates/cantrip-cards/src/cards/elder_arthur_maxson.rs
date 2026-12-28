use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, your_creature_tokens};
use cantrip_mechanics::{effects, targets, training};
use cantrip_oracle as oracle;

/// Training is a triggered ability (CR 702.149a), given to each creature token you control in layer 6 (CR 613.1f); each
/// instance triggers separately (CR 702.149b).
pub static CARD: CardDef = CardDef {
    delayed: &[training::TRIGGER],
    statics: &[static_ability(
        Layer::Ability,
        your_creature_tokens,
        grant_delayed_ability,
        "Creature tokens you control have training. (Whenever a creature token you control attacks with another creature with greater power, put a +1/+1 counter on that token.)",
    )],
    abilities: &[ability(
        sacrifice(1, targets::filters::another_creature),
        effects::this_gains_indestructible,
        "Blind Betrayal \u{2014} Sacrifice another creature: Elder Arthur Maxson gains indestructible until end of turn.",
    )],
    ..oracle::ELDER_ARTHUR_MAXSON
};
