use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE;
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a creature, flip a coin. If you win the flip, destroy that creature." (CR
/// 510.2, 705.1). The flip is made even when that creature has died of the damage; it is no longer there to be destroyed then
/// (CR 400.7).
fn flip_coin_if_win_flip(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won && let Target::Object(creature) = item.subject {
        g.destroy(creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
        flip_coin_if_win_flip,
        "Whenever this creature deals combat damage to a creature, flip a coin. If you win the flip, destroy that creature.",
    )],
    ..oracle::CREEPY_DOLL
};
