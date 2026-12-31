use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

/// "If you've cast an instant or sorcery spell this turn" (CR 603.4): an intervening "if", asked as the beginning of combat begins and
/// as the ability resolves. The spells cast this turn count as they were cast (CR 601.2i), countered ones too.
fn cast_an_instant_or_sorcery_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    history::instants_and_sorceries_cast_this_turn(q, asker.controller) >= 1
}

/// "The greatest mana value among instant and sorcery spells you've cast this turn" (CR 202.3e, 601.2i): each at the mana value it was
/// cast with, an X counted as it was chosen. A copy of a spell was not cast (CR 707.10), so it is none of them.
fn greatest_instant_or_sorcery_mana_value_cast_this_turn(g: &mut dyn Game, you: PlayerId) -> u32 {
    g.history().casts_by(you).filter(|c| c.is(CardType::Instant) || c.is(CardType::Sorcery)).map(|c| c.value(&*g)).max().unwrap_or(0)
}

/// "Create an X/X blue and red Elemental creature token with flying and haste, where X is the greatest mana value among instant and
/// sorcery spells you've cast this turn" (CR 111.1, 111.4, 707.2): X is read as the ability resolves, and the token is made at that size
/// (`create_sized`), so it is never a 0/0 for a moment.
fn create_an_x_x_blue_and_red_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_instant_or_sorcery_mana_value_cast_this_turn(g, item.controller) as i32;
    tokens::create_sized(g, item.object, item.controller, &ELEMENTAL_BLUE_RED_FLYING_HASTE, (x, x), 1)?;
    Ok(())
}

/// The blue and red Elemental creature token with flying and haste that Rootha makes (CR 111.4): 0/0 as the token is defined, its size
/// given by `create_sized`.
pub static ELEMENTAL_BLUE_RED_FLYING_HASTE: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Red).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Haste]),
    text: "Flying, haste",
    ..token!(Elemental)
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_BLUE_RED_FLYING_HASTE];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::STEP_BEGAN, triggers::beginning_of_your_combat),
        create_an_x_x_blue_and_red_elemental,
        "At the beginning of combat on your turn, if you've cast an instant or sorcery spell this turn, create an X/X blue and red Elemental creature token with flying and haste, where X is the greatest mana value among instant and sorcery spells you've cast this turn.",
    )
    .condition(cast_an_instant_or_sorcery_this_turn)],
    ..oracle::ROOTHA_MASTERING_THE_MOMENT
};
