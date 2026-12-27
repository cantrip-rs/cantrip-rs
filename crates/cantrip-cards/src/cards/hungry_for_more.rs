use cantrip_api::*;
use cantrip_mechanics::{delayed, flashback, tokens};
use cantrip_oracle as oracle;

/// The 3/1 black and red Vampire creature token with trample, lifelink, and haste (CR 111.3).
static VAMPIRE: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Black).0 | ColorSet::of(Color::Red).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Trample, Keyword::Lifelink, Keyword::Haste]),
    ..token!(Vampire)
};

/// "Create a 3/1 black and red Vampire creature token with trample, lifelink, and haste. Sacrifice it at the beginning of the next
/// end step." (CR 111.1, 603.7c): the delayed ability is about exactly the token made, so it is sacrificed at the next end step
/// whatever happens to it before then (CR 701.21a).
fn hungry_for_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &VAMPIRE, 1)?;
    delayed::at_next_end_step_about(g, item, 0, &made);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], hungry_for_more),
    ways: &[flashback::way(cost("{1}{B}{R}"), "Flashback {1}{B}{R}")],
    delayed: &[delayed_trigger(delayed::sacrifice_created, "Sacrifice it at the beginning of the next end step.")],
    ..oracle::HUNGRY_FOR_MORE
};

pub static EXTRA: &[&CardDef] = &[&VAMPIRE];
