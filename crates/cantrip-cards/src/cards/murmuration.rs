use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, plus_pt, your_of_subtype};
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

const BIRDS: &str = "Birds you control get +1/+1 and have vigilance.";

/// The 1/2 blue Bird creature token with flying named Storm Crow (CR 111.4).
pub static STORM_CROW: CardDef = CardDef {
    name: "Storm Crow",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Bird]),
    power: Some(1),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..CardDef::BLANK
};

/// "For each spell you've cast this turn, create a ... Storm Crow" (CR 601.2i, 707.10): the casts in the history as the
/// ability resolves, countered spells and those cast before this enchantment was there included; a copy was not cast.
fn a_crow_for_each_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spells = g.history().casts_by(item.controller).count() as u32;
    if spells > 0 {
        tokens::create(g, item.controller, &STORM_CROW, spells)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // One effect in two layers (CR 613.6): vigilance in layer 6, then +1/+1 in layer 7c to the same permanents.
    statics: &[
        static_ability(Layer::Ability, your_of_subtype::<{ lands::sub(Subtype::Bird) }>, have_vigilance, BIRDS),
        static_ability(Layer::PtModify, your_of_subtype::<{ lands::sub(Subtype::Bird) }>, plus_pt::<1, 1>, BIRDS).continues(),
    ],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        a_crow_for_each_spell,
        "At the beginning of your end step, for each spell you've cast this turn, create a 1/2 blue Bird creature token with flying named Storm Crow.",
    )],
    ..oracle::MURMURATION
};

pub static EXTRA: &[&CardDef] = &[&STORM_CROW];
