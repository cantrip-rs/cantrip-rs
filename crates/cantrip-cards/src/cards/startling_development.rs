use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature becomes a blue Serpent with base power and toughness 4/4." With the target gone the spell does
/// nothing (CR 608.2b).
fn creature_becomes_a_blue_serpent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = targets::object(g, item, 0);
    effects::become_until_end_of_turn(g, item, creature.as_slice(), ColorSet::of(Color::Blue), Subtype::Serpent, 4, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], creature_becomes_a_blue_serpent),
    abilities: &[triggers::cycling(mana("{1}"), "Cycling {1} ({1}, Discard this card: Draw a card.)")],
    ..oracle::STARTLING_DEVELOPMENT
};
