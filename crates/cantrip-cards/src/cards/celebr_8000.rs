use cantrip_api::*;
use cantrip_mechanics::effects::gain_until_end_of_turn;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// "Roll two six-sided dice. For each result of 1, this creature gets +1/+1 until end of turn. For each other result, it
/// gains the indicated ability until end of turn. If you rolled doubles, it also gains double strike until end of turn"
/// (CR 706.2, 706.3a, 611.2): each die is read after every modifier; a result outside 1 to 6 grants nothing, but two equal
/// results are still doubles (ruling 2022-10-07).
fn roll_for_abilities(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let results: Vec<i32> = g.roll_dice(item.controller, 6, 2).iter().map(|roll| roll.result).collect();
    let this = item.object;
    if !g.is_on_battlefield(this) {
        return Ok(());
    }
    let ones = results.iter().filter(|&&result| result == 1).count() as i32;
    pump(g, this, this, ones, ones);
    g.end_sentence();
    instruction(g, |g| {
        for &result in &results {
            let keyword = match result {
                2 => Keyword::Menace,
                3 => Keyword::Vigilance,
                4 => Keyword::Lifelink,
                5 => Keyword::Flying,
                6 => Keyword::Indestructible,
                _ => continue,
            };
            gain_until_end_of_turn(g, this, this, keyword);
        }
    });
    g.end_sentence();
    if results.len() == 2 && results[0] == results[1] {
        gain_until_end_of_turn(g, this, this, Keyword::DoubleStrike);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        roll_for_abilities,
        "At the beginning of combat on your turn, roll two six-sided dice. For each result of 1, this creature gets +1/+1 until end of turn. For each other result, it gains the indicated ability until end of turn. If you rolled doubles, it also gains double strike until end of turn.",
    )],
    ..oracle::CELEBR_8000
};
