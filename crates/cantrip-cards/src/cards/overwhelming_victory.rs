use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Overwhelming Victory deals 5 damage to target creature. Each creature you control gains trample and gets +X/+0 until end of
/// turn, where X is the amount of excess damage dealt this way." (CR 120.10, 608.2c, 611.2c): the excess the damage procedure found,
/// on whatever it was really dealt to; the creatures are those you control as it resolves, the damaged one too while it is there.
/// With no excess they still gain trample. An illegal target stops the whole spell (CR 608.2b).
fn damage_then_your_creatures_grow_by_the_excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let excess = g.damage_result(item.object, item.target(0), 5).excess();
    g.end_sentence();
    effects::pump_and_trample_creatures_you_control(g, item, excess as i32, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], damage_then_your_creatures_grow_by_the_excess),
    ..oracle::OVERWHELMING_VICTORY
};
