use cantrip_api::*;
use cantrip_mechanics::{partner_with, tokens, triggers};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_LIFELINK];

/// "Whenever one or more artifacts you control enter, create a 1/1 white Soldier creature token with lifelink. This ability triggers
/// only once each turn." (CR 603.2c, 603.6a): the trigger fires on the batch of artifacts entering together, and the once-per-turn
/// limit is kept as `triggers_each_turn(1)` with the batch grouped by `once_per_batch` (as Elvish Archivist does).
pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Pippin, Warden of Isengard",
            "Partner with Pippin, Warden of Isengard (When this creature enters, target player may put Pippin into their hand from their library, then shuffle.)"
        ),
        triggered(
            triggers::ARTIFACT_YOU_CONTROL_ENTERS,
            tokens::create_a_soldier_with_lifelink,
            "Whenever one or more artifacts you control enter, create a 1/1 white Soldier creature token with lifelink. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1)
        .once_per_batch(),
    ],
    ..oracle::MERRY_WARDEN_OF_ISENGARD
};
