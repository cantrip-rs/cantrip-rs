use cantrip_api::*;
use cantrip_mechanics::{library, tokens, triggers};
use cantrip_oracle as oracle;

/// The 4/4 black Zombie Warrior creature token with vigilance that Oketra makes.
pub static ZOMBIE_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Vigilance]),
    ..token!(Zombie Warrior)
};

/// "Create a 4/4 black Zombie Warrior creature token with vigilance."
fn create_zombie_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ZOMBIE_WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_SPELL_YOU_CAST,
            create_zombie_warrior,
            "Whenever you cast a creature spell, create a 4/4 black Zombie Warrior creature token with vigilance.",
        ),
        triggered(
            triggers::THIS_DIES_OR_IS_EXILED,
            |g, item| library::may_put_what_this_became_into_library(g, item, LibraryPlace::FromTop(2)).map(drop),
            "When God-Eternal Oketra dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.",
        ),
    ],
    ..oracle::GOD_ETERNAL_OKETRA
};

pub static EXTRA: &[&CardDef] = &[&ZOMBIE_WARRIOR];
