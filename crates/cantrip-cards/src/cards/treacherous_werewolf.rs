use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_with_threshold, plus_pt};
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

const THRESHOLD: &str =
    "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and has \"When this creature dies, you lose 4 life.\"";

/// Threshold (CR 207.2c) is one effect in two layers: the granted ability (CR 613.1f), then +2/+2 (CR 613.4c), which continues it
/// (CR 613.6). The ability is judged as the creature last existed (CR 603.10a), so the threshold must hold just before it dies.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(THIS_DIES, effects::you_lose_life::<4>, "When this creature dies, you lose 4 life.")],
    statics: &[
        static_ability(Layer::Ability, itself_with_threshold, grant_delayed_ability, THRESHOLD),
        static_ability(Layer::PtModify, itself_with_threshold, plus_pt::<2, 2>, THRESHOLD).continues(),
    ],
    ..oracle::TREACHEROUS_WEREWOLF
};
