use cantrip_api::*;
use cantrip_mechanics::{delayed, replicate, tokens};
use cantrip_oracle as oracle;

/// The 3/3 blue Weird creature token with defender and flying (CR 111.4, 702.9, 702.3). No other printed card makes it.
pub static WEIRD: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Defender, Keyword::Flying]),
    text: "Defender\nFlying",
    ..token!(Weird)
};

/// "Create a 3/3 blue Weird creature token with defender and flying. Exile it at the beginning of the next end step." (CR 111.1,
/// 603.7): the token is created, and the delayed ability is about exactly that token (CR 603.7c), so only it is exiled, and only
/// while it is still where the text left it (CR 400.7).
fn create_weird_exiled_at_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let created = tokens::create(g, item.controller, &WEIRD, 1)?;
    delayed::at_next_end_step_about(g, item, 0, &created);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&WEIRD];

/// Replicate (CR 702.56a) copies it for each time its replicate cost was paid, and each copy makes its own token.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_weird_exiled_at_end_step),
    kicker: multikicker(mana("{2}{U}")),
    abilities: &[replicate::trigger("Replicate {2}{U} (When you cast this spell, copy it for each time you paid its replicate cost.)")],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::THUNDERHEADS
};
