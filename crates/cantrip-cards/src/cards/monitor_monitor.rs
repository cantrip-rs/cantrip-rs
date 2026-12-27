use cantrip_api::*;
use cantrip_mechanics::{attractions, choose};
use cantrip_oracle as oracle;

macro_rules! reroll_questions {
    ($($face:literal)*) => {
        [$((
            Question::new("Pay", concat!("pay {cost} to reroll the die that shows ", $face, "?"), "", "Reroll", "Keep it").no_default(),
            concat!("Reroll how many dice that show ", $face),
        )),*]
    };
}

/// The questions for each number a die of up to twenty sides shows, of the one die rolled and of how many dice; the player must know
/// it to choose.
static REROLL: [(Question, &str); 20] = reroll_questions![1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20];
static REROLL_A_HIGHER_ONE: (Question, &str) = (
    Question::new("Pay", "pay {cost} to reroll the die that shows more than 20?", "", "Reroll", "Keep it").no_default(),
    "Reroll how many dice that show the next number above 20",
);
static REROLL_THOSE: Question = Question::new("Pay", "pay {cost} to reroll the chosen dice?", "", "Reroll", "Keep them").no_default();

fn your_dice(_: &dyn Game, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

/// "You may pay {1} to reroll one or more dice you rolled" (CR 706.2b): one payment for any of the dice rolled together (the ruling of
/// 2022-10-07), chosen by the numbers they show, as dice that show the same are alike. "Once each turn" is the core's
/// (`static_rules::rerolls`), used up by paying and not by keeping the dice.
fn pay_one(g: &mut dyn Game, asker: &Asker, naturals: &[u32]) -> Result<Vec<usize>, Suspend> {
    let words = |shown: u32| REROLL.get(shown as usize - 1).unwrap_or(&REROLL_A_HIGHER_ONE);
    let (again, question): (Vec<usize>, _) = match *naturals {
        [shown] => (vec![0], &words(shown).0),
        _ => {
            let mut faces = naturals.to_vec();
            faces.sort_unstable();
            faces.dedup();
            let mut again = Vec::new();
            for shown in faces {
                let alike: Vec<usize> = (0..naturals.len()).filter(|&i| naturals[i] == shown).collect();
                let n = choose::number(g, asker.controller, asker.source, 0, alike.len() as u32, words(shown).1)?;
                again.extend(alike.into_iter().take(n as usize));
            }
            (again, &REROLL_THOSE)
        }
    };
    let paid = !again.is_empty() && g.may_pay(*asker, asker.source, cost("{1}"), question)?;
    Ok(if paid { again } else { Vec::new() })
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::THIS_CREATURE_ENTERS_OPEN_AN_ATTRACTION],
    rerolls: &[RerollRule { applies: your_dice, pay: pay_one }],
    ..oracle::MONITOR_MONITOR
};
