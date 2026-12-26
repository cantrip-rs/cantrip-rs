use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_with_threshold};
use cantrip_mechanics::{hand, triggers};
use cantrip_oracle as oracle;

/// Threshold (CR 207.2c) gives this enchantment the triggered ability in the ability layer (CR 613.1f), so a spell cast with fewer
/// than seven cards in the graveyard triggers nothing (CR 603.2).
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        hand::may_put_a_creature_card_onto_battlefield,
        "Whenever an opponent casts a spell, you may put a creature card from your hand onto the battlefield.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_threshold,
        grant_delayed_ability,
        "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this enchantment has \"Whenever an opponent casts a spell, you may put a creature card from your hand onto the battlefield.\"",
    )],
    ..oracle::HUNTING_GROUNDS
};
