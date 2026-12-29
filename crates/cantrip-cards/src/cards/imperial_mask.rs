use cantrip_api::*;
use cantrip_mechanics::{copy, statics};
use cantrip_oracle as oracle;

/// Nobody has a teammate (CR 102.3) in a game that is not between teams.
fn each_teammate_creates_a_copy(_: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// "When this enchantment enters, if it's not a token, each of your teammates creates a token that's a copy of this enchantment" (CR
/// 603.4, 102.3): a player has teammates only in a game between teams, and there is no such game here (`surge`), so nobody creates one.
/// "You have hexproof" (CR 702.11c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        cantrip_mechanics::triggers::THIS_ENTERS,
        each_teammate_creates_a_copy,
        "When this enchantment enters, if it's not a token, each of your teammates creates a token that's a copy of this enchantment.",
    )
    .condition(copy::not_a_token)],
    player_keywords: &[statics::YOU_HAVE_HEXPROOF],
    ..oracle::IMPERIAL_MASK
};
