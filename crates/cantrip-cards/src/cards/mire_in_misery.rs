use cantrip_api::*;
use cantrip_mechanics::each_opponent_sacrifices;
use cantrip_oracle as oracle;

/// "Each opponent sacrifices a creature or enchantment of their choice." (CR 701.21a, 101.4): chosen in turn order, then all
/// sacrificed at once. The opponent picks among both kinds together (the ruling), so one with no enchantment sacrifices a creature.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| {
        let chars = q.chars(id);
        chars.is(CardType::Creature) || chars.is(CardType::Enchantment)
    })
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::MIRE_IN_MISERY };
