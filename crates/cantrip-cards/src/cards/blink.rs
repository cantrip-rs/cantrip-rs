use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 black Alien Angel artifact creature token of chapters II and IV, a colored artifact.
pub static ALIEN_ANGEL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::FirstStrike, Keyword::Vigilance]),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_creature_spell),
        effects::this_isnt_a_creature_until_end_of_turn,
        "Whenever an opponent casts a creature spell, this token isn't a creature until end of turn.",
    )],
    text: "First strike, vigilance\nWhenever an opponent casts a creature spell, this token isn't a creature until end of turn.",
    ..token!(Alien Angel)
};

/// "Choose target creature. Its owner shuffles it into their library, then investigates." (CR 701.24a, 701.16a): the owner, whoever
/// controls it, gets the Clue, and a token shuffled in has an owner too (CR 111.2). An illegal target does neither (CR 608.2b).
fn shuffle_in_and_its_owner_investigates(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(creature).owner;
    library::shuffle_first_target_in(g, item)?;
    tokens::investigate(g, owner)
}

fn create_an_alien_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ALIEN_ANGEL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, shuffle_in_and_its_owner_investigates, "I \u{2014} Choose target creature. Its owner shuffles it into their library, then investigates.")
            .targets(&[targets::CREATURE]),
        chapter(2, create_an_alien_angel, "II \u{2014} Create a 2/2 black Alien Angel artifact creature token with first strike, vigilance, and \"Whenever an opponent casts a creature spell, this token isn't a creature until end of turn.\""),
        chapter(3, shuffle_in_and_its_owner_investigates, "III \u{2014} Choose target creature. Its owner shuffles it into their library, then investigates.")
            .targets(&[targets::CREATURE]),
        chapter(4, create_an_alien_angel, "IV \u{2014} Create a 2/2 black Alien Angel artifact creature token with first strike, vigilance, and \"Whenever an opponent casts a creature spell, this token isn't a creature until end of turn.\""),
    ],
    ..oracle::BLINK
};

pub static EXTRA: &[&CardDef] = &[&ALIEN_ANGEL, &tokens::CLUE];
