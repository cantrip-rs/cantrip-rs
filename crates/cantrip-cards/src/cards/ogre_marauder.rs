use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers};
use cantrip_oracle as oracle;

/// "It gains 'this creature can't be blocked' until end of turn unless defending player sacrifices a creature of their choice"
/// (CR 701.21a, 509.1b): the defending player may sacrifice one creature they control as this resolves. If they don't, this creature
/// gains the ability, which an effect that takes its abilities away takes too.
fn gains_cant_be_blocked_unless_defending_player_sacrifices(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(defending) = g.defending_player(item.object) {
        if !effects::may_sacrifice(g, defending, item.object, select::creature_permanents(select::up_to(1)))?.is_empty() {
            return Ok(());
        }
    }
    effects::this_gains_until_end_of_turn(g, item, Keyword::CantBeBlocked)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        gains_cant_be_blocked_unless_defending_player_sacrifices,
        "Whenever this creature attacks, it gains \"this creature can't be blocked\" until end of turn unless defending player sacrifices a creature of their choice.",
    )],
    ..oracle::OGRE_MARAUDER
};
