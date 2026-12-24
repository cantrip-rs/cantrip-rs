use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 red and white Soldier creature token with haste that Assemble the Legion makes (CR 111.4): a card-local token, since the
/// shared white Soldier is not this one.
pub static SOLDIER: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Soldier)
};

/// "Put a muster counter on this enchantment, then create a 1/1 red and white Soldier creature token with haste for each muster
/// counter on this enchantment" (CR 122.1, 608.2h): the counter goes on only while the enchantment is still on the battlefield, and
/// the count is its muster counters after that, or as it last was on the battlefield (CR 608.2h) when it has left. The Soldiers
/// come regardless. Aria of Flame's ruling is the same pattern.
fn muster(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Muster, 1);
    g.end_sentence();
    let count = g.obj(item.object).counters(CounterKind::Muster) as u32;
    tokens::create(g, item.controller, &SOLDIER, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        muster,
        "At the beginning of your upkeep, put a muster counter on this enchantment. Then create a 1/1 red and white Soldier creature token with haste for each muster counter on this enchantment.",
    )],
    ..oracle::ASSEMBLE_THE_LEGION
};

pub static EXTRA: &[&CardDef] = &[&SOLDIER];
