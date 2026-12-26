use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_with_threshold};
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// Threshold (CR 207.2c) gives it a second upkeep trigger in the ability layer (CR 613.1f). Each of the two triggers for itself as
/// the upkeep begins (CR 603.2b) and asks for itself, so either counter may be declined.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "At the beginning of your upkeep, you may put a +1/+1 counter on this creature.",
    )],
    delayed: &[triggered(
        YOUR_UPKEEP,
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "At the beginning of your upkeep, you may put another +1/+1 counter on this creature.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_threshold,
        grant_delayed_ability,
        "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature has \"At the beginning of your upkeep, you may put another +1/+1 counter on this creature.\"",
    )],
    ..oracle::CHLOROPHANT
};
