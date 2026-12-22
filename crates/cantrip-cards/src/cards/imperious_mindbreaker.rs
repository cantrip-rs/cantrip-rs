use cantrip_api::*;
use cantrip_mechanics::{effects, soulbond, statics, triggers};
use cantrip_oracle as oracle;

/// "Each opponent mills cards equal to its toughness" (CR 701.17a): the toughness is the creature's as it resolves (CR 608.2h),
/// a toughness less than 0 milling none, and each opponent mills that many together (CR 701.17a, one event for all of them).
fn each_opponent_mills_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let toughness = u32::try_from(g.chars(item.object).toughness.unwrap_or_default()).unwrap_or_default();
    effects::each_opponent_of_mills(g, item.controller, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its pairing, made when either creature enters.
    abilities: &soulbond::SOULBOND,
    // The ability each creature of the pair has (CR 613.1f, 113.6): "Whenever this creature attacks" triggers on its own attack
    // (CR 508.1m, 603.2), whatever it attacks, and mills per the toughness above.
    delayed: &[triggered(
        when(EventMask::ATTACKS, triggers::this_attacks),
        each_opponent_mills_its_toughness,
        "Whenever this creature attacks, each opponent mills cards equal to its toughness.",
    )],
    // "As long as Imperious Mindbreaker is paired with another creature, each of those creatures has ..." (CR 702.95b pairs them;
    // CR 613.1f, layer 6).
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::grant_delayed_ability,
        "As long as Imperious Mindbreaker is paired with another creature, each of those creatures has \"Whenever this creature attacks, each opponent mills cards equal to its toughness.\"",
    )],
    ..oracle::IMPERIOUS_MINDBREAKER
};
