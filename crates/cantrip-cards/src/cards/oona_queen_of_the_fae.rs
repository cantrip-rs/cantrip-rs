use cantrip_api::*;
use cantrip_mechanics::{choose_color, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 blue and black Faerie Rogue creature token with flying (CR 111.1, 111.4).
pub static BLUE_BLACK_FAERIE_ROGUE: CardDef = CardDef {
    // Blue (bit 1) and black (bit 2).
    colors: Some(ColorSet(0b00110)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Faerie Rogue)
};

/// "Choose a color. Target opponent exiles the top X cards of their library. For each card of the chosen color exiled this
/// way, create a 1/1 blue and black Faerie Rogue creature token with flying." (CR 107.3a, 608.2c-d): the color is chosen as
/// the ability resolves (the ruling), X is the one announced. A card counts if it went to exile and is that color there, so a
/// multicolored card counts and a colorless one never does; the tokens are made together.
fn exile_then_faeries(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let color = choose_color(g, item.controller, item.object)?;
    let top = cantrip_mechanics::top_of_library(g, opponent, item.x as usize);
    let exiled = g.exile_all(&top);
    let count = exiled.iter().filter(|&&card| g.obj(card).zone.is(ZoneKind::Exile) && g.chars(card).colors.has(color)).count();
    g.end_sentence();
    tokens::create(g, item.controller, &BLUE_BLACK_FAERIE_ROGUE, count as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{U/B}"),
        exile_then_faeries,
        "{X}{U/B}: Choose a color. Target opponent exiles the top X cards of their library. For each card of the chosen color exiled this way, create a 1/1 blue and black Faerie Rogue creature token with flying.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::OONA_QUEEN_OF_THE_FAE
};

pub static EXTRA: &[&CardDef] = &[&BLUE_BLACK_FAERIE_ROGUE];
