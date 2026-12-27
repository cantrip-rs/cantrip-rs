use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("DealDamage", "have it deal the damage to each creature?", "", "Deal damage", "Don't");

/// "Slice and Dice deals 4 damage to each creature" (CR 120.3): every creature on the battlefield as it resolves, all dealt at once.
fn deal_four_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 4);
    Ok(())
}

/// "When you cycle this card, you may have it deal 1 damage to each creature" (CR 603.5, 702.29c): asked as it resolves; declining
/// deals nothing.
fn may_deal_one_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::damage_each_creature(g, item, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], deal_four_to_each_creature),
    abilities: &[
        triggers::cycling(mana("{2}{R}"), "Cycling {2}{R} ({2}{R}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, may_deal_one_to_each_creature, "When you cycle this card, you may have it deal 1 damage to each creature."),
    ],
    ..oracle::SLICE_AND_DICE
};
