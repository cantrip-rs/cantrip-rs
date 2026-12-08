use cantrip_api::*;
use cantrip_mechanics::{fight, targets, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "It deals that much damage to target opponent" (CR 120.3, 608.2h): this creature is the source, all the damage dealt to it at
/// once (however many sources, lethal or not) is the amount, and it may be gone by now, in which case it deals the damage as it
/// last existed (CR 113.7a). With its only target no longer legal the ability does not resolve (CR 608.2b).
fn it_deals_that_much_damage_to_target_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, item.target(0), item.matched_damage_amount());
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_TAKES_DAMAGE,
            it_deals_that_much_damage_to_target_opponent,
            "Whenever this creature is dealt damage, it deals that much damage to target opponent.",
        )
        .damage_amount()
        .targets(&[targets::OPPONENT]),
        ability(
            cost("{2}{R}, {T}"),
            fight::this_fights_first_target,
            "{2}{R}, {T}: This creature fights another target creature.",
        )
        .targets(&[targets::OTHER_CREATURE]),
    ],
    ..oracle::BRASH_TAUNTER
};
