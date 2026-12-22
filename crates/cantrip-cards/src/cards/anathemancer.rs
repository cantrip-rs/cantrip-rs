use cantrip_api::*;
use cantrip_mechanics::{nonbasic_lands_controlled, targets, triggers::THIS_ENTERS, unearth};
use cantrip_oracle as oracle;

/// "it deals damage to target player equal to the number of nonbasic lands that player controls" (CR 120.3): counted as the
/// ability resolves (CR 608.2h), not as it was put on the stack; a count of 0 deals no damage at all (CR 120.8).
fn burn_target_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let amount = count_u32(nonbasic_lands_controlled(g, player));
    g.damage(item.object, Target::Player(player), amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            burn_target_player,
            "When this creature enters, it deals damage to target player equal to the number of nonbasic lands that player controls.",
        )
        .targets(&[targets::PLAYER]),
        unearth::ability(mana("{5}{B}{R}"), "Unearth {5}{B}{R}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::ANATHEMANCER
};
