use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, targets, tokens};
use cantrip_oracle as oracle;

/// I: "Create a 1/1 white Human Soldier creature token." (CR 111.1).
fn recruit_a_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, 1)?;
    Ok(())
}

/// III: "If you control a creature with power 4 or greater, draw two cards." (CR 608.2c): asked only as it resolves, no
/// intervening "if", so it triggers whatever the board is.
fn draw_two_if_ferocious(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ferocious::you_control(g, item.controller) {
        effects::draw(g, item, 2)?;
    }
    Ok(())
}

/// IV: "Create a Gold token." (CR 111.10c).
fn create_a_gold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GOLD, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, recruit_a_soldier, "I \u{2014} Create a 1/1 white Human Soldier creature token."),
        chapter(2, effects::plus_one_counters_on_target::<3>, "II \u{2014} Put three +1/+1 counters on target creature you control.").targets(&[targets::CREATURE_YOU_CONTROL]),
        chapter(3, draw_two_if_ferocious, "III \u{2014} If you control a creature with power 4 or greater, draw two cards."),
        chapter(4, create_a_gold, "IV \u{2014} Create a Gold token."),
    ],
    ..oracle::THE_FIRST_IROAN_GAMES
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER, &tokens::GOLD];
