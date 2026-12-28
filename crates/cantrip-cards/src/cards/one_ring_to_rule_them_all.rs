use cantrip_api::*;
use cantrip_mechanics::{effects, library, the_ring};
use cantrip_oracle as oracle;

/// Chapter I: "The Ring tempts you, then each player mills cards equal to your Ring-bearer's power." The temptation comes first
/// (CR 701.54a), so the Ring-bearer it makes is the one whose power counts. Its power is read as the chapter resolves, and a
/// creature with no power, or a negative one, mills none (CR 107.1b). With no Ring-bearer, each player mills none.
fn ring_tempts_you_then_each_player_mills_ring_bearers_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    the_ring::the_ring_tempts_you(g, item)?;
    let power = g.ring_bearer(item.controller).and_then(|bearer| g.chars(bearer).power).unwrap_or(0).max(0) as u32;
    library::each_player_mills(g, power);
    Ok(())
}

/// Chapter II: "Destroy all nonlegendary creatures." Every creature on the battlefield as it resolves that is not legendary
/// then (CR 608.2c, 613.1d), whoever controls it, destroyed at once (CR 701.8a, 101.4).
fn destroy_all_nonlegendary_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let mut doomed = effects::creatures_on_the_battlefield(g);
    doomed.retain(|&id| !g.chars(id).supertypes.legendary);
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, ring_tempts_you_then_each_player_mills_ring_bearers_power, "I \u{2014} The Ring tempts you, then each player mills cards equal to your Ring-bearer's power."),
        chapter(2, destroy_all_nonlegendary_creatures, "II \u{2014} Destroy all nonlegendary creatures."),
        chapter(
            3,
            effects::each_opponent_loses_life_for_each_creature_card_in_their_graveyard,
            "III \u{2014} Each opponent loses 1 life for each creature card in that player's graveyard.",
        ),
    ],
    ..oracle::ONE_RING_TO_RULE_THEM_ALL
};
