use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 colorless Insect artifact creature token with flying that Canoptek Scarab Swarm creates.
pub static INSECT: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Insect)
};

/// "Exile target player's graveyard. For each artifact or land card exiled this way, create a 1/1 colorless Insect artifact creature token
/// with flying." (CR 406.2, 608.2c, 111.1): the whole graveyard leaves at once, the cards that reached exile are counted there, one that
/// is both an artifact and a land once, and the tokens are created together.
fn exile_and_make_insects(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    let exiled = g.exile_all(&cards);
    let counted = exiled
        .iter()
        .filter(|&&card| {
            let chars = g.chars(card);
            g.obj(card).zone.is(ZoneKind::Exile) && (chars.is(CardType::Artifact) || chars.is(CardType::Land))
        })
        .count();
    g.end_sentence();
    tokens::create(g, item.controller, &INSECT, counted as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_and_make_insects,
        "Feeder Mandibles — When this creature enters, exile target player's graveyard. For each artifact or land card exiled this way, create a 1/1 colorless Insect artifact creature token with flying.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::CANOPTEK_SCARAB_SWARM
};

pub static EXTRA: &[&CardDef] = &[&INSECT];
