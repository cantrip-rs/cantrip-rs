use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Inflame deals 2 damage to each creature dealt damage this turn." The creatures on the battlefield as the spell resolves that
/// were dealt damage earlier this turn, from any source (CR 120.2, 608.2c). Damage that was prevented was not dealt (CR 615.6).
fn inflame(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_where(g, item, 2, |g, id| history::was_dealt_damage_this_turn(g.history(), id));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], inflame),
    ..oracle::INFLAME
};
