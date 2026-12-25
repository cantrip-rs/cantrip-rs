use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// The 3/3 black Angel creature token with flying (CR 111.4): no other printed card makes it.
static ANGEL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Angel)
};

pub static EXTRA: &[&CardDef] = &[&ANGEL];

/// "Exile it and each other player creates a 3/3 black Angel creature token with flying": the card it became in the graveyard, if
/// it is still there (CR 400.7e); the Angels are made either way, as no "if you do" ties them to the exile. Every player but the
/// ability's controller makes one, and the Angels enter together (CR 608.2f).
fn exile_it_and_each_other_player_makes_an_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_what_it_became(g, item.object);
    let angel = g.card_id(&ANGEL);
    let angels: Vec<(CardId, PlayerId)> = g.state().apnap().filter(|&p| p != item.controller).map(|p| (angel, p)).collect();
    g.create_tokens_together(&angels)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_it_and_each_other_player_makes_an_angel,
        "When this creature dies, exile it and each other player creates a 3/3 black Angel creature token with flying.",
    )],
    ..oracle::HAUNTED_ANGEL
};
