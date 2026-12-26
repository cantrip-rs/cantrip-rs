use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_with_threshold, plus_pt};
use cantrip_mechanics::{effects, triggers::THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY};
use cantrip_oracle as oracle;

const THRESHOLD: &str = "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and has \"When this creature becomes the target of a spell or ability, sacrifice it.\"";

/// Threshold (CR 207.2c) is one effect in two layers: the triggered ability in the ability layer (CR 613.1f), then +2/+2 in the
/// power and toughness layer (CR 613.4c), which continues it (CR 613.6).
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY,
        effects::sacrifice_self,
        "When this creature becomes the target of a spell or ability, sacrifice it.",
    )],
    statics: &[
        static_ability(Layer::Ability, itself_with_threshold, grant_delayed_ability, THRESHOLD),
        static_ability(Layer::PtModify, itself_with_threshold, plus_pt::<2, 2>, THRESHOLD).continues(),
    ],
    ..oracle::BONESHARD_SLASHER
};
