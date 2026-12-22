use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const AGAIN: Question = Question::new(
    "FieryGambit", "flip another coin?", "If you lose a flip, Fiery Gambit has no effect", "Flip again", "Stop",
).no_default();

/// The choice to stop comes after each flip won, any number of them (the 2004-12-01 rulings); the results add up.
fn flip_until_you_lose_or_stop(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut won = 0;
    loop {
        if !g.flip_coin(you) {
            return Ok(());
        }
        won += 1;
        if !effects::ask_may(g, you, item.object, Purpose::Ask(&AGAIN))? {
            break;
        }
    }
    g.end_sentence();
    if let Some(creature) = targets::object(g, item, 0) {
        g.damage_together(&[(item.object, Target::Object(creature), 3)]);
    }
    g.end_sentence();
    if won >= 2 {
        let each: Vec<_> = g.state().opponents(you).map(|p| (item.object, Target::Player(p), 6)).collect();
        g.damage_together(&each);
    }
    g.end_sentence();
    if won >= 3 {
        g.draw(you, 9);
        let lands: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
        g.untap_together(&lands);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], flip_until_you_lose_or_stop),
    ..oracle::FIERY_GAMBIT
};
