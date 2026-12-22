use cantrip_api::*;
use cantrip_mechanics::{suspend, targets};
use cantrip_oracle as oracle;

/// "Add {R} for each card in target opponent's hand. Until end of turn, you don't lose this mana as steps and phases end. Exile
/// Rousing Refrain with three time counters on it." (CR 106.4, 500.5, 608.2h). The count is the opponent's hand as the spell
/// resolves. An illegal target fizzles the spell (CR 608.2b): no mana is added and the card is not exiled.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else {
        return Ok(());
    };
    let n = g.hand_of(opponent).len() as u32;
    if n > 0 {
        g.add_mana_until_end_of_turn(item.controller, Mana::R, n);
    }
    g.end_sentence();
    suspend::exile_with_time_counters(g, item.object, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    abilities: &[suspend::ability(mana("{1}{R}"), "Suspend 3\u{2014}{1}{R}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}{R}") }),
    ..oracle::ROUSING_REFRAIN
};
