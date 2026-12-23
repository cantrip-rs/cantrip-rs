use cantrip_api::*;
use cantrip_mechanics::tokens::{self, RABBIT};
use cantrip_mechanics::{effects, tempting_offer};
use cantrip_oracle as oracle;

/// "Each opponent may draw a card and create a 1/1 white Rabbit creature token."
const OFFER: Question = Question::new("Draw", "draw a card and create a 1/1 white Rabbit creature token?", "Both happen, for you", "Draw and create", "Don't");

/// "Draw a card and create a 1/1 white Rabbit creature token", for the controller.
fn you_draw_and_create(g: &mut dyn Game, you: PlayerId) -> Result<(), Suspend> {
    g.draw(you, 1);
    tokens::create(g, you, &RABBIT, 1)?;
    Ok(())
}

/// "Draw a card and create a 1/1 white Rabbit creature token. Then each opponent may draw a card and create a 1/1 white Rabbit
/// creature token. For each opponent who does, you draw a card and you create a 1/1 white Rabbit creature token." An opponent who
/// can't draw a card can't accept, and is not asked (CR 121.3, 608.2d). Once every
/// opponent has decided, those who accepted draw in turn order (CR 121.2c) and their tokens are created together (ruling
/// 2013-10-17); the controller then does it again once for each of them, one after another.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    you_draw_and_create(g, you)?;
    let accepted = tempting_offer::accepting_opponents(g, you, |g, opponent| {
        Ok(!g.cant_draw(opponent, 1) && effects::ask_may(g, opponent, item.object, Purpose::Ask(&OFFER))?)
    })?;
    for &opponent in &accepted {
        g.draw(opponent, 1);
    }
    let rabbits: Vec<Together> = accepted.iter().map(|&player| Together::CreateTokens { token: &RABBIT, player, count: 1 }).collect();
    g.together(&rabbits);
    for _ in &accepted {
        you_draw_and_create(g, you)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TEMPT_WITH_BUNNIES };

pub static EXTRA: &[&CardDef] = &[&RABBIT];
