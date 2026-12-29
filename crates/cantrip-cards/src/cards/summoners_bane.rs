use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// The 2/2 blue Illusion creature token that Summoner's Bane makes (CR 111.4). Jace, Cunning Castaway's has an ability besides.
pub static ILLUSION: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Illusion)
};

pub static EXTRA: &[&CardDef] = &[&ILLUSION];

/// "Counter target creature spell. Create a 2/2 blue Illusion creature token." (CR 701.6a, 111.2): you get the token, not the
/// spell's controller (the ruling), and also when the spell can't be countered; with its one target gone the spell doesn't resolve
/// (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    tokens::create(g, item.controller, &ILLUSION, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_SPELL], effect), ..oracle::SUMMONERS_BANE };
