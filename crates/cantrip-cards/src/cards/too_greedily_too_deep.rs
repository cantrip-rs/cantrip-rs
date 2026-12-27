use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Put target creature card from a graveyard onto the battlefield under your control. That creature deals damage equal to its power
/// to each other creature." (CR 110.2a, 608.2c, 120.3): a card that could not enter stays where it is and deals nothing, and one that
/// is not a creature on the battlefield has no power (CR 208.3) and deals none.
fn reanimate_then_damage_each_other_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    if !g.is_on_battlefield(creature) {
        return Ok(());
    }
    g.end_sentence();
    fight::deals_damage_equal_to_its_power_to_each_other_creature(g, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD], reanimate_then_damage_each_other_creature),
    ..oracle::TOO_GREEDILY_TOO_DEEP
};
