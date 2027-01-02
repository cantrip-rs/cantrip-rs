use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Flip three coins. For each flip you win, create a 1/1 red Goblin creature token that's tapped and attacking." (CR 705.1, 508.4,
/// 101.4): the three flipped at once; one token per win, made together, its controller choosing what each attacks.
fn flip_three_coins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wins = g.flip_coins(item.controller, 3).iter().filter(|&&won| won).count();
    g.end_sentence();
    let goblin = g.card_id(&tokens::GOBLIN);
    create_attacking_of_your_choice(g, item.controller, item.object, goblin, wins, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        flip_three_coins,
        "Whenever this creature attacks, flip three coins. For each flip you win, create a 1/1 red Goblin creature token that's tapped and attacking.",
    )],
    ..oracle::GOBLIN_TRAPRUNNER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
