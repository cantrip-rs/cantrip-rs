use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{delayed, tokens};
use cantrip_oracle as oracle;

/// The 1/1 red Pirate creature token with menace and haste that Daring Piracy makes (CR 111.1, 111.4). Only this card makes it,
/// so it stays here.
pub static PIRATE_RED_MENACE_HASTE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Menace, Keyword::Haste]),
    text: "Menace, haste",
    ..token!(Pirate)
};

/// "At the beginning of combat on your turn, create a 1/1 red Pirate creature token with menace and haste." (CR 603.1, 111.1):
/// the token is made under the ability's controller. The next sentence, "Exile it at the beginning of the next end step" (CR
/// 603.7), is set up about what this made alone, one trigger for all of it, so a later permanent is not exiled (CR 400.7).
fn create_a_pirate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &PIRATE_RED_MENACE_HASTE, 1)?;
    if !made.is_empty() {
        delayed::at_next_end_step_about(g, item, 0, &made);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        create_a_pirate,
        "At the beginning of combat on your turn, create a 1/1 red Pirate creature token with menace and haste. Exile it at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::DARING_PIRACY
};

pub static EXTRA: &[&CardDef] = &[&PIRATE_RED_MENACE_HASTE];
