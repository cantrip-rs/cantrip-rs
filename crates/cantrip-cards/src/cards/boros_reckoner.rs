use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "It deals that much damage to any target" (CR 120.3, 608.2h): as Brash Taunter's, with any target instead of an opponent. This
/// creature is the source, and the amount is all the damage dealt to it at once.
fn it_deals_that_much_damage_to_any_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, item.target(0), item.matched_damage_amount());
    Ok(())
}

/// "Whenever this creature is dealt damage, it deals that much damage to any target." and "{R/W}: This creature gains first strike
/// until end of turn." (CR 702.7a, 613.1f): the first strike is this creature's own, given by `this_gains_first_strike`.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_TAKES_DAMAGE,
            it_deals_that_much_damage_to_any_target,
            "Whenever this creature is dealt damage, it deals that much damage to any target.",
        )
        .damage_amount()
        .targets(&[targets::ANY]),
        ability(
            cost("{R/W}"),
            effects::this_gains_first_strike,
            "{R/W}: This creature gains first strike until end of turn.",
        ),
    ],
    ..oracle::BOROS_RECKONER
};
