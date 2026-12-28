use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::CREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on Eshki. If that spell's power is 4 or greater, draw a card. If that spell's power is 6 or greater,
/// Eshki deals damage equal to Eshki's power to each opponent." (CR 122.1a, 608.2c, 608.2h): three instructions in order.
/// The spell's power is read as each is followed, as it last was on the stack if it has left it; Eshki's after the counter,
/// as it last was on the battlefield if it has left, and no damage for none or a negative one (CR 107.1b).
fn grow_draw_and_roar(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    effects::plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    if g.chars(spell).power.unwrap_or(0) >= 4 {
        effects::draw(g, item, 1)?;
    }
    g.end_sentence();
    if g.chars(spell).power.unwrap_or(0) >= 6 {
        let power = targets::power_or_last_known(g, item.object).max(0) as u32;
        effects::damage_each_opponent(g, item, power);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_SPELL_YOU_CAST,
        grow_draw_and_roar,
        "Whenever you cast a creature spell, put a +1/+1 counter on Eshki. If that spell's power is 4 or greater, draw a card. If that spell's power is 6 or greater, Eshki deals damage equal to Eshki's power to each opponent.",
    )],
    ..oracle::ESHKI_TEMURS_ROAR
};
