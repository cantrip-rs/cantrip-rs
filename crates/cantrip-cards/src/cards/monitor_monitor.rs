use cantrip_api::*;
use cantrip_mechanics::attractions;
use cantrip_oracle as oracle;

macro_rules! reroll_questions {
    ($($face:literal)*) => {
        [$(Question::new("Pay", concat!("pay {cost} to reroll the die that shows ", $face, "?"), "", "Reroll", "Keep it").no_default()),*]
    };
}

/// The question for each number a die of up to twenty sides shows; the player must know it to choose.
static REROLL: [Question; 20] = reroll_questions![1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20];
static REROLL_A_HIGHER_ONE: Question = Question::new("Pay", "pay {cost} to reroll the die that shows more than 20?", "", "Reroll", "Keep it").no_default();

fn your_dice(_: &dyn Game, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

/// "You may pay {1} to reroll one or more dice you rolled" (CR 706.2b). Dice are rolled one at a time here, so it is asked of one
/// die: "once each turn" is the core's (`static_rules::rerolls`), used up by paying and not by keeping the die.
fn pay_one(g: &mut dyn Game, asker: &Asker, natural: u32) -> Result<bool, Suspend> {
    let question = REROLL.get(natural as usize - 1).unwrap_or(&REROLL_A_HIGHER_ONE);
    g.may_pay(*asker, asker.source, cost("{1}"), question)
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::THIS_CREATURE_ENTERS_OPEN_AN_ATTRACTION],
    rerolls: &[RerollRule { applies: your_dice, pay: pay_one }],
    ..oracle::MONITOR_MONITOR
};
