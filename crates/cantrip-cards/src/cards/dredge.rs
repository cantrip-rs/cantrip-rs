use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_one_of};
use cantrip_oracle as oracle;

/// "Sacrifice a creature or land." (CR 701.21a): the controller chooses one creature or land they control to sacrifice. With
/// none to choose from, nothing is sacrificed and the spell goes on to draw.
fn sacrifice_a_creature_or_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let eligible: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Land))
        .collect();
    sacrifice_one_of(g, item.controller, item.object, 1, eligible)?;
    Ok(())
}

/// "Draw a card." The second sentence of the spell, after the sacrifice (CR 608.2c).
fn sacrifice_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_a_creature_or_land(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], sacrifice_then_draw), ..oracle::DREDGE };
