use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// "Jamie McCrimmon gets +X/+X until end of turn, where X is that spell's mana value" (CR 611.2a, 202.3, 608.2h): the spell's mana value
/// as it is on the stack, its {X} counted as chosen (CR 202.3e), or as it last was there if it has left.
fn gets_the_spells_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(spell) = item.subject {
        let x = g.mana_value(spell) as i32;
        pump(g, item.object, item.object, x, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::HISTORIC_SPELL_YOU_CAST,
        gets_the_spells_mana_value,
        "Whenever you cast a historic spell, Jamie McCrimmon gets +X/+X until end of turn, where X is that spell's mana value.",
    )],
    ..oracle::JAMIE_MCCRIMMON
};
