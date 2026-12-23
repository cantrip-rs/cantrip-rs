use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_TAKES_DAMAGE;
use cantrip_oracle as oracle;

/// "Whenever this creature is dealt damage, each opponent gains that much life" (CR 119.3, 120.4b, 603.2c): the damage dealt at
/// once is the amount, read as the trigger resolves, and every opponent of the ability's controller gains it, whoever dealt the
/// damage. The controller gains nothing; a creature that died still makes its trigger go on the stack (CR 603.10).
fn each_opponent_gains_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = item.matched_damage_amount() as i32;
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    for opponent in opponents {
        g.gain_life(opponent, amount);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        each_opponent_gains_that_much_life,
        "Whenever this creature is dealt damage, each opponent gains that much life.",
    )
    .damage_amount()],
    ..oracle::GROLLUB
};
