use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top X cards of your library", then the land, blue and red cards among those that reached exile counted (CR 608.2c): all
/// the Treasures together, then the draws, then one damage event of that much to each opponent (the rulings). A card that is
/// blue and red counts for both; the colors are words of this spell's text (CR 612.2).
fn culminate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, u32::from(item.x) as usize);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    let words = g.words(item.object);
    let count = |g: &dyn Game, of: &dyn Fn(&Chars) -> bool| exiled.iter().filter(|&&card| of(&g.chars(card))).count() as u32;
    let lands = count(g, &|card| card.is(CardType::Land));
    let blue = count(g, &|card| card.colors.has(words.color(Color::Blue)));
    let red = count(g, &|card| card.colors.has(words.color(Color::Red)));
    g.end_sentence();
    tokens::create(g, you, &tokens::TREASURE, lands)?;
    g.end_sentence();
    g.draw(you, blue);
    g.end_sentence();
    effects::damage_each_opponent(g, item, red);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], culminate),
    ..oracle::CULMINATION_OF_STUDIES
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
