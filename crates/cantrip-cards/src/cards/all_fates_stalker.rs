use cantrip_api::*;
use cantrip_mechanics::{exile_target_until_leaves_effect, lands, targets, triggers::THIS_ENTERS, warp};
use cantrip_oracle as oracle;

/// Warp is a keyword: `warp::way`, with its end-step exile and recast (CR 702.185).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this creature enters, exile up to one target non-Assassin creature until this creature leaves the battlefield.",
    )
    .targets(&[up_to_one(targets::creature_not_of_subtype::<{ lands::sub(Subtype::Assassin) }>)])],
    ways: &[warp::way(mana("{1}{W}"), "Warp {1}{W}")],
    end_step_riders: warp::RIDERS,
    delayed: &[warp::EXILE],
    ..oracle::ALL_FATES_STALKER
};
