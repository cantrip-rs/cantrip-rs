use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature if it has the least power or is tied for least power among creatures on the battlefield." (CR
/// 608.2b): the least power is taken from the creatures on the battlefield as the spell resolves, the target included.
fn destroy_if_least_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let battlefield = g.state().battlefield().to_vec();
    let least = battlefield.iter().copied()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .filter_map(|id| g.chars(id).power)
        .min();
    if g.chars(creature).power.is_some() && g.chars(creature).power == least {
        destroy_target(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_if_least_power),
    ..oracle::WRETCHED_BANQUET
};
