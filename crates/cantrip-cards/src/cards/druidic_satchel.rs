use cantrip_api::*;
use cantrip_mechanics::{tokens, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top card of your library. If it's a creature card, create a 1/1 green Saproling creature token. If it's a land card,
/// put that card onto the battlefield under your control. If it's a noncreature, nonland card, you gain 2 life." (CR 701.20a,
/// 608.2c): a land creature card does both of the first two, and a card that is no land stays on top (the rulings). An empty library
/// reveals nothing, and nothing else happens.
fn reveal_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.reveal(you, &[top]);
    let card = g.chars(top);
    let (creature, land) = (card.is(CardType::Creature), card.is(CardType::Land));
    if creature {
        g.end_sentence();
        tokens::create_a_saproling(g, item)?;
    }
    if land {
        g.end_sentence();
        g.put_onto_battlefield(top, you, false)?;
    }
    if !creature && !land {
        g.end_sentence();
        g.gain_life(you, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP),
        reveal_the_top_card,
        "{2}, {T}: Reveal the top card of your library. If it's a creature card, create a 1/1 green Saproling creature token. If it's a land card, put that card onto the battlefield under your control. If it's a noncreature, nonland card, you gain 2 life.",
    )],
    ..oracle::DRUIDIC_SATCHEL
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
