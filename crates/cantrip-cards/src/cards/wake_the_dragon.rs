use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets, tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// The 6/6 black and red Dragon creature token with flying, menace, and its own trigger (CR 111.3). The artifact is one the player
/// the damage was dealt to controls as the trigger is put on the stack, and is kept with no duration (CR 603.3d, 611.2a).
static DRAGON: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Black).0 | ColorSet::of(Color::Red).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(6),
    toughness: Some(6),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Menace]),
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::gain_control_of_target,
        "Whenever this token deals combat damage to a player, gain control of target artifact that player controls.",
    )
    .targets(&[targets::ARTIFACT_THAT_PLAYER_CONTROLS])],
    ..token!(Dragon)
};

/// "Create a 6/6 black and red Dragon creature token with flying, menace, and 'Whenever this token deals combat damage to a player,
/// gain control of target artifact that player controls.'" (CR 111.1.)
fn wake_the_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DRAGON, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], wake_the_dragon),
    ways: &[flashback::way(cost("{6}{B}{R}"), "Flashback {6}{B}{R}")],
    ..oracle::WAKE_THE_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&DRAGON];
