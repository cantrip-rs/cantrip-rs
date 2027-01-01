use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, spent};
use cantrip_oracle as oracle;

/// "Adamant — If at least three black mana was spent to cast this spell, mill four cards." (CR 207.2c, 701.17a)
///
/// "You may choose a creature card in your graveyard. If you do, return it to the battlefield with an additional +1/+1 counter on it."
/// (CR 608.2d, 614.1c, 122.6): not a target, and chosen after the mill, so a card just milled can be the one.
fn mill_four_then_return_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if spent::three::<{ Mana::B as u8 }>(g, item.object) {
        effects::you_mill::<4>(g, item)?;
    }
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let chosen = choose::select_whether_or_not_it_can_enter(g, you, item.object, Purpose::PutOntoBattlefield, graveyard, select::creature_cards(select::up_to(1)))?;
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield_with_counters(card, you, false, &[(CounterKind::PlusOne, 1)])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], mill_four_then_return_a_creature), ..oracle::CAULDRONS_GIFT };
