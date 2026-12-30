use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("DrawThree", "have Combustible Gearhulk's controller draw three cards?", "", "Draw three", "Don't").no_default();

/// "When this creature enters, target opponent may have you draw three cards. If the player doesn't, you mill three cards, then this
/// creature deals damage to that player equal to the total mana value of those cards" (CR 603.5, 701.17): the targeted opponent decides
/// as the ability resolves. If the target has become illegal (CR 608.2b), nothing happens.
fn opponent_may_have_you_draw_three_or_take_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, opponent, item.object, Purpose::Ask(&ASK))? {
        effects::draw(g, item, 3)?;
    } else {
        let milled = g.mill_result(item.controller, 3).milled;
        let total: u32 = milled.iter().map(|&card| g.mana_value(card)).sum();
        g.damage(item.object, Target::Player(opponent), total);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, opponent_may_have_you_draw_three_or_take_damage, "When this creature enters, target opponent may have you draw three cards. If the player doesn't, you mill three cards, then this creature deals damage to that player equal to the total mana value of those cards.")
        .targets(&[targets::OPPONENT])],
    ..oracle::COMBUSTIBLE_GEARHULK
};
