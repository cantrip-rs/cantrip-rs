use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, tokens};
use cantrip_oracle as oracle;

/// "Roll X six-sided dice, where X is the number of Bobbleheads you control. Create a tapped Treasure token for each even result. If you
/// rolled 6 exactly seven times, you win the game." (CR 706.2, 104.2b): the dice are one roll, X is counted once, and only the dice of this resolution count
/// (the rulings).
fn roll_the_dice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = permanents_with_subtype_you_control(g, you, g.words(item.object).subtype(Subtype::Bobblehead));
    let results: Vec<i32> = g.roll_dice(you, 6, x as u32).iter().map(|roll| roll.result).collect();
    g.end_sentence();
    let even = results.iter().filter(|&&result| result % 2 == 0).count();
    tokens::create_tapped(g, you, &tokens::TREASURE, even as u32)?;
    g.end_sentence();
    if results.iter().filter(|&&result| result == 6).count() == 7 {
        effects::you_win_the_game(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{1}, {T}"),
            roll_the_dice,
            "{1}, {T}: Roll X six-sided dice, where X is the number of Bobbleheads you control. Create a tapped Treasure token for each even result. If you rolled 6 exactly seven times, you win the game.",
        ),
    ],
    ..oracle::LUCK_BOBBLEHEAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
