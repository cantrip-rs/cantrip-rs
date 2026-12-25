use cantrip_api::*;
use cantrip_mechanics::{choose, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a number of ... tokens ... equal to the amount of mana spent to cast it" (CR 601.2h, 111.1): all the mana spent on any part
/// of its cost, read from the spell, which answers still once it has left the stack (CR 608.2h). Its caster creates them, whoever
/// Abby then enters under.
fn an_infected_for_each_mana_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spent = g.obj(item.object).spent.total() as u32;
    tokens::create(g, item.controller, &tokens::CORDYCEPS_INFECTED, spent)?;
    Ok(())
}

/// "Partner—Survivors" (CR 702.124) only lets a deck have two commanders: it does nothing in play.
pub static CARD: CardDef = CardDef {
    enters_under: Some(choose::enters_under_an_opponent),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        an_infected_for_each_mana_spent,
        "When you cast this spell, create a number of 1/1 black Fungus Zombie creature tokens named Cordyceps Infected equal to the amount of mana spent to cast it.",
    )],
    ..oracle::ABBY_MERCILESS_SOLDIER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CORDYCEPS_INFECTED];
