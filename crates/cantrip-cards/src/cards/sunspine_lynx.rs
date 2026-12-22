use cantrip_api::*;
use cantrip_mechanics::nonbasic_lands_controlled;
use cantrip_mechanics::statics::{damage_cant_be_prevented, players_cant_gain_life};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "It deals damage to each player equal to the number of nonbasic lands that player controls" (CR 120.3): each player's own
/// count, as the ability resolves (CR 608.2h), dealt to every player at once; a player who controls none is dealt no damage
/// at all (CR 120.8).
fn burn_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hits: Vec<(ObjectId, Target, u32)> =
        g.state().apnap().map(|p| (item.object, Target::Player(p), count_u32(nonbasic_lands_controlled(g, p)))).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cant_gain_life: &[players_cant_gain_life],
    unpreventable_damage: &[damage_cant_be_prevented],
    abilities: &[triggered(THIS_ENTERS, burn_each_player, "When this creature enters, it deals damage to each player equal to the number of nonbasic lands that player controls.")],
    ..oracle::SUNSPINE_LYNX
};
