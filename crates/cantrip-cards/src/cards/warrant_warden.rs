use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Put target attacking or blocking creature on top of its owner's library." The target is an attacking or blocking creature
/// as the spell is cast and again as it resolves (CR 608.2b); if it has left combat or the battlefield, the spell does nothing.
pub static WARRANT: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], effects::put_first_target_on_top_of_library),
    ..oracle::WARRANT
};

/// The 4/4 white and blue Sphinx creature token with flying and vigilance Warden makes (CR 111.1, 702.9a, 702.20a).
static SPHINX: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::White).0 | ColorSet::of(Color::Blue).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Vigilance]),
    ..token!(Sphinx)
};

/// "Create a 4/4 white and blue Sphinx creature token with flying and vigilance." (CR 111.1): one Sphinx under the controller of
/// the resolving spell.
fn create_a_sphinx(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SPHINX, 1)?;
    Ok(())
}

pub static WARDEN: CardDef = CardDef { spell: spell(&[], create_a_sphinx), ..oracle::WARDEN };

pub static CARD: CardDef = CardDef { split: Some((&WARRANT, &WARDEN)), ..oracle::WARRANT_WARDEN };

pub static EXTRA: &[&CardDef] = &[&WARRANT, &WARDEN, &SPHINX];
