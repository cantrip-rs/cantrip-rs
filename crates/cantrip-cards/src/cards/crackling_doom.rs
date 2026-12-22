use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power};
use cantrip_oracle as oracle;

/// "Crackling Doom deals 2 damage to each opponent. Each opponent sacrifices a creature with the greatest power among
/// creatures that player controls." (CR 120.3, 701.21a, 101.4, 608.2c): the damage is dealt to every opponent together; the
/// sacrifice does not depend on it (the rulings), and each opponent, in turn order, picks among their creatures tied for the
/// greatest power, all the picks being sacrificed together.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent(g, item, 2);
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    greatest_power::sacrifice_one_with_the_greatest_power(g, item.object, &opponents).map(|_| ())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::CRACKLING_DOOM };
