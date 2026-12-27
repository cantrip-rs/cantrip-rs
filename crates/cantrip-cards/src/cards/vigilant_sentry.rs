use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_with_threshold, plus_pt};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const THRESHOLD: &str = "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has \"{T}: Target attacking or blocking creature gets +3/+3 until end of turn.\"";

/// Threshold (CR 207.2c) is one effect in two layers: the granted ability (CR 613.1f), then +1/+1 (CR 613.4c), which continues it
/// (CR 613.6).
pub static CARD: CardDef = CardDef {
    delayed: &[ability(TAP, effects::target_creature_gets::<3, 3>, "{T}: Target attacking or blocking creature gets +3/+3 until end of turn.")
        .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE])],
    statics: &[
        static_ability(Layer::Ability, itself_with_threshold, grant_delayed_ability, THRESHOLD),
        static_ability(Layer::PtModify, itself_with_threshold, plus_pt::<1, 1>, THRESHOLD).continues(),
    ],
    ..oracle::VIGILANT_SENTRY
};
