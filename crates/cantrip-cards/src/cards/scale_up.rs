use cantrip_api::*;
use cantrip_mechanics::{effects, overload, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature you control becomes a green Wurm with base power and toughness 6/4." Overloaded
/// (CR 702.96a), "each creature you control" does: the creatures are those on the battlefield as it resolves (CR 611.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures = overload::affected(g, item, |chars, controller| chars.is(CardType::Creature) && controller == you);
    effects::become_until_end_of_turn(g, item, &creatures, ColorSet::of(Color::Green), Subtype::Wurm, 6, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    overload: Some(mana("{4}{G}{G}")),
    ..oracle::SCALE_UP
};
