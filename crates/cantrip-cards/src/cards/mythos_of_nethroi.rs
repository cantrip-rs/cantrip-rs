use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonland permanent if it's a creature or if {G}{W} was spent to cast this spell." (CR 601.2h, 608.2b): the mana
/// spent on this spell is read from the spell itself as it resolves.
fn destroy_if_creature_or_gw_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let spent = g.obj(item.object).spent;
    let gw_spent = spent.get(Mana::G) > 0 && spent.get(Mana::W) > 0;
    if g.chars(permanent).is(CardType::Creature) || gw_spent {
        destroy_target(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], destroy_if_creature_or_gw_spent),
    ..oracle::MYTHOS_OF_NETHROI
};
