use cantrip_api::*;
use cantrip_mechanics::{library, select, targets, the_ring, tokens, triggers};
use cantrip_oracle as oracle;

/// Smaug, the legendary Dragon token of chapter III. The Treasures are its last controller's (CR 603.10a).
pub static SMAUG: CardDef = CardDef {
    name: "Smaug",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Dragon]),
    power: Some(6),
    toughness: Some(6),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Haste]),
    abilities: &[triggered(triggers::THIS_DIES, create_fourteen_treasures, "When Smaug dies, create fourteen Treasure tokens.")],
    text: "Flying, haste\nWhen Smaug dies, create fourteen Treasure tokens.",
    ..CardDef::BLANK
};

fn create_fourteen_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 14, false)?;
    Ok(())
}

/// "Up to one target creature can't block for as long as you control this Saga. The Ring tempts you." The duration doesn't begin if
/// the Saga is no longer under its controller's control as this resolves (CR 611.2b), and the Ring tempts them all the same.
fn cant_block_and_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::WhileSourceControlled);
    }
    the_ring::the_ring_tempts_you(g, item)
}

/// "A Mountain card", basic or not, which may be left unfound (CR 701.23b); the word is read through this card's text (CR 612.2).
const MOUNTAIN_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Mountain)]).called("Mountain");

fn find_a_mountain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, MOUNTAIN_CARD, false)?;
    Ok(())
}

fn create_smaug(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SMAUG, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, cant_block_and_the_ring_tempts_you, "I \u{2014} Up to one target creature can't block for as long as you control this Saga. The Ring tempts you.")
            .targets(&[targets::CREATURE.optional()]),
        chapter(2, find_a_mountain, "II \u{2014} Search your library for a Mountain card, put it onto the battlefield, then shuffle."),
        chapter(3, create_smaug, "III \u{2014} Create Smaug, a legendary 6/6 red Dragon creature token with flying, haste, and \"When Smaug dies, create fourteen Treasure tokens.\""),
    ],
    ..oracle::THERE_AND_BACK_AGAIN
};

pub static EXTRA: &[&CardDef] = &[&SMAUG, &tokens::TREASURE];
