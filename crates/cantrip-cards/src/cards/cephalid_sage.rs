use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_with_threshold};
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Threshold (CR 207.2c) gives it the triggered ability in the ability layer (CR 613.1f), so it has the ability as it enters
/// (CR 603.6a) only with seven cards in the graveyard then.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        THIS_ENTERS,
        effects::draw_then_discard::<3, 2>,
        "When this creature enters, draw three cards, then discard two cards.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_threshold,
        grant_delayed_ability,
        "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature has \"When this creature enters, draw three cards, then discard two cards.\"",
    )],
    ..oracle::CEPHALID_SAGE
};
