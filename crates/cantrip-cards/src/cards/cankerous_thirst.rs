use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{pump, spent, targets};
use cantrip_oracle as oracle;

const SHRINK: Question =
    Question::new("GetMinusThreeMinusThree", "have the first targeted creature get -3/-3 until end of turn?", "{B} was spent to cast this spell", "Get -3/-3", "Don't");
const GROW: Question =
    Question::new("GetPlusThreePlusThree", "have the second targeted creature get +3/+3 until end of turn?", "{G} was spent to cast this spell", "Get +3/+3", "Don't");

/// "If {B} was spent to cast this spell, you may have target creature get -3/-3 until end of turn. If {G} was spent to cast this spell,
/// you may have target creature get +3/+3 until end of turn." (CR 601.2h, 611.2a): both creatures are targeted whatever is spent, since
/// targets are chosen before mana is paid (CR 601.2c), and may be the same one (CR 115.3). Each "may" is asked as its sentence is
/// followed, if its mana was spent on any part of the cost and its creature is still a legal target (CR 608.2b).
fn shrink_and_grow_by_mana_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = Asker::spell(item.object, item.controller);
    if let Some(creature) = targets::object(g, item, 0) {
        if spent::one::<{ Mana::B as u8 }>(g, &asker) && ask_may(g, item.controller, item.object, Purpose::Ask(&SHRINK))? {
            pump(g, item.object, creature, -3, -3);
        }
    }
    g.end_sentence();
    if let Some(creature) = targets::object(g, item, 1) {
        if spent::one::<{ Mana::G as u8 }>(g, &asker) && ask_may(g, item.controller, item.object, Purpose::Ask(&GROW))? {
            pump(g, item.object, creature, 3, 3);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE], shrink_and_grow_by_mana_spent),
    ..oracle::CANKEROUS_THIRST
};
