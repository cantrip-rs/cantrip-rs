use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You may return another creature you control to its owner's hand. If you do, this creature gains indestructible until end of
/// turn." The grant follows only when a creature was returned (CR 608.2c).
fn may_return_another_creature_then_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let another_creature = |q: &dyn Query, id| id != item.object && q.chars(id).is(CardType::Creature);
    if effects::may_return_one_you_control_to_hand(g, item, another_creature)? {
        effects::this_gains_indestructible(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}"),
        may_return_another_creature_then_indestructible,
        "{1}{G}: You may return another creature you control to its owner's hand. If you do, this creature gains indestructible until end of turn.",
    )],
    ..oracle::TEMUR_SABERTOOTH
};
