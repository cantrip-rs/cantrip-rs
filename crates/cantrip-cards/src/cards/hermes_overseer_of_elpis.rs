use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 blue Bird creature token with flying and vigilance that Hermes makes.
pub static BIRD: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Vigilance]),
    text: "Flying, vigilance",
    ..token!(Bird)
};

pub static EXTRA: &[&CardDef] = &[&BIRD];

/// "Create a 1/1 blue Bird creature token with flying and vigilance." (CR 111.1, 111.4): one token, under its controller's
/// control (the controller of the trigger, which is Hermes's controller, CR 603.3).
fn create_a_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BIRD, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            create_a_bird,
            "Whenever you cast a noncreature spell, create a 1/1 blue Bird creature token with flying and vigilance.",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Bird) }>),
            effects::scry_two,
            "Whenever you attack with one or more Birds, scry 2.",
        )
        .once_per_batch(),
    ],
    ..oracle::HERMES_OVERSEER_OF_ELPIS
};
