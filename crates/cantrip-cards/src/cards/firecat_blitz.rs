use cantrip_api::*;
use cantrip_mechanics::{delayed, flashback, lands, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 red Elemental Cat creature token with haste (CR 111.4, 702.10).
pub static ELEMENTAL_CAT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Elemental Cat)
};

/// "Create X 1/1 red Elemental Cat creature tokens with haste. Exile them at the beginning of the next end step" (CR 107.3, 603.7c): X
/// is the one announced, or the number of Mountains sacrificed for the flashback cost, and only these tokens are exiled.
fn create_elemental_cats(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &ELEMENTAL_CAT, item.x as u32)?;
    if !made.is_empty() {
        delayed::at_next_end_step_about(g, item, 0, &made);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_elemental_cats),
    ways: &[flashback::way(cost("{R}{R}").and(measured(&pay::chosen::SACRIFICE, targets::filters::land_type::<{ lands::sub(Subtype::Mountain) }>)), "Flashback\u{2014}{R}{R}, Sacrifice X Mountains. (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile them at the beginning of the next end step.")],
    ..oracle::FIRECAT_BLITZ
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_CAT];
