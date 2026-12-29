use cantrip_api::*;
use cantrip_mechanics::{choose, devoid, select, tokens::create, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The 4/4 colorless Eldrazi Angel creature token with flying and vigilance.
static ELDRAZI_ANGEL: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Vigilance]),
    ..token!(Eldrazi Angel)
};

/// "Sacrifice any number of creatures each with base power or toughness 1 or less" (CR 701.21a, 608.2d, 208.4b): base values, so
/// counters and pumps do not matter. "Create that many" counts what was sacrificed (CR 608.2c), and the creatures are gone first.
fn sacrifice_small_creatures_for_angels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut small = g.permanents_of(you);
    small.retain(|&p| {
        let c = g.chars(p);
        c.is(CardType::Creature) && (c.base_power.is_some_and(|n| n <= 1) || c.base_toughness.is_some_and(|n| n <= 1))
    });
    let chosen = choose::select(g, you, item.object, Purpose::Sacrifice, small, select::creature_cards(select::ANY_NUMBER))?;
    let sacrificed = g.sacrifice(you, &chosen).count();
    g.end_sentence();
    create(g, you, &ELDRAZI_ANGEL, sacrificed)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        THIS_ENTERS,
        sacrifice_small_creatures_for_angels,
        "When this creature enters, sacrifice any number of creatures each with base power or toughness 1 or less. Create that many 4/4 colorless Eldrazi Angel creature tokens with flying and vigilance.",
    )],
    ..oracle::ANGELIC_ABERRATION
};

pub static EXTRA: &[&CardDef] = &[&ELDRAZI_ANGEL];
