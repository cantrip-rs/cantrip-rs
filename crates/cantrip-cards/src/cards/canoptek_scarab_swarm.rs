use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The 1/1 colorless Insect artifact creature token with flying (CR 111.4).
static INSECT_ARTIFACT: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Insect)
};

/// Flying is a core keyword. "Feeder Mandibles \u{2014} When this creature enters, exile target player's graveyard. For each
/// artifact or land card exiled this way, create a 1/1 colorless Insect artifact creature token with flying." (CR 406.2,
/// 608.2c, 701.7a): the whole graveyard leaves at once; a card that reached exile and is an artifact, a land or both counts
/// once (the ruling), and the tokens are made together.
fn feeder_mandibles(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    let exiled = g.exile_all(&cards);
    let fed = exiled
        .iter()
        .filter(|&&card| {
            let chars = g.chars(card);
            g.obj(card).zone.is(ZoneKind::Exile) && (chars.is(CardType::Artifact) || chars.is(CardType::Land))
        })
        .count();
    g.end_sentence();
    tokens::create(g, item.controller, &INSECT_ARTIFACT, fed as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        feeder_mandibles,
        "Feeder Mandibles \u{2014} When this creature enters, exile target player's graveyard. For each artifact or land card exiled this way, create a 1/1 colorless Insect artifact creature token with flying.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::CANOPTEK_SCARAB_SWARM
};

pub static EXTRA: &[&CardDef] = &[&INSECT_ARTIFACT];
