use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Rile deals 1 damage to target creature you control. That creature gains trample until end of turn. Draw a card."
/// (CR 120.3, 611.2a): the creature gains trample even when the damage is prevented (the ruling), and is destroyed for lethal
/// damage only after the card is drawn (CR 704.3).
fn rile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.damage(item.object, Target::Object(creature), 1);
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], rile), ..oracle::RILE };
