use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, tokens, triggers};
use cantrip_oracle as oracle;

const SACRIFICE: Question = Question::new(
    "SacrificeNontokenCreature",
    "sacrifice a nontoken creature?",
    "If you do, create X 2/2 green Wolf creature tokens, where X is the sacrificed creature's toughness",
    "Sacrifice a creature",
    "Don't sacrifice",
);

/// "At the beginning of your end step, you may sacrifice a nontoken creature. If you do, create X 2/2 green Wolf creature tokens,
/// where X is the sacrificed creature's toughness." (CR 701.21, 608.2h): the choice is asked as the ability resolves, and
/// X is the toughness the creature last had on the battlefield, read before the sacrifice (2011-01-22 ruling). Nothing is asked
/// without a nontoken creature that can be sacrificed (CR 701.21).
fn sacrifice_a_nontoken_creature_for_wolves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.obj(id).token && g.can_sacrifice(you, id))
        .collect::<Vec<_>>();
    if creatures.is_empty() || !effects::ask_may(g, you, item.object, Purpose::Ask(&SACRIFICE))? {
        return Ok(());
    }
    let Some(&creature) = choose::select(g, you, item.object, Purpose::Sacrifice, creatures, select::cards(select::exactly(1)))?.first()
    else {
        return Ok(());
    };
    let x = g.chars(creature).toughness.unwrap_or(0).max(0) as u32;
    let sacrificed = g.sacrifice(you, &[creature]);
    if !sacrificed.is_empty() {
        tokens::create(g, you, &tokens::WOLF, x)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        sacrifice_a_nontoken_creature_for_wolves,
        "At the beginning of your end step, you may sacrifice a nontoken creature. If you do, create X 2/2 green Wolf creature tokens, where X is the sacrificed creature's toughness.",
    )],
    ..oracle::FEED_THE_PACK
};
pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
