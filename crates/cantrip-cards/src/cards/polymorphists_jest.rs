use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, each creature target player controls loses all abilities and becomes a blue Frog with base power and
/// toughness 1/1." (CR 608.2h, 611.2c): the creatures that player controls as it resolves, and no later ones.
fn frogs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    effects::each_loses_all_abilities_and_becomes(g, item, &creatures, Color::Blue, Subtype::Frog, 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], frogs), ..oracle::POLYMORPHISTS_JEST };
