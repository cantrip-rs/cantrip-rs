use cantrip_api::*;
use cantrip_mechanics::{flashback, statics, tokens};
use cantrip_oracle as oracle;

/// "The number of cards with flashback you own in exile" (CR 702.34a, 108.3): those that have flashback themselves there, whoever exiled
/// them. One exiled face down has no characteristics (CR 406.3a), and one that has flashback only while something is so in the graveyard
/// (Viral Spawning) has none in exile.
fn cards_with_flashback_you_own_in_exile(q: &dyn LayerQuery, you: PlayerId) -> usize {
    let has_flashback = |id: ObjectId| q.cards().get(q.chars(id).card).ways.iter().any(|way| way.kind == WayKind::Flashback && way.condition.is_none());
    q.state().zone(Zone::exile(you)).iter().filter(|&&id| q.state().obj(id).is_card() && q.state().obj(id).owner == you && has_flashback(id)).count()
}

/// The token's characteristic-defining ability (CR 604.3, 613.4a), counted for the player who controls the token as they are now.
fn power_and_toughness_are_the_storm(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.state().obj(source).controller;
    let count = (statics::instant_and_sorcery_cards_in_your_graveyard(q, source) + cards_with_flashback_you_own_in_exile(q, you)) as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

/// The red Elemental creature token (CR 111.4).
pub static ELEMENTAL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    keywords: Keywords::of(&[Keyword::Trample]),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_the_storm,
        "This token's power and toughness are each equal to the number of instant and sorcery cards in your graveyard plus the number of cards with flashback you own in exile.",
    )
    .lost_pt(0, 0)],
    text: "Trample\nThis token's power and toughness are each equal to the number of instant and sorcery cards in your graveyard plus the number of cards with flashback you own in exile.",
    ..token!(Elemental)
};

/// "Create a red Elemental creature token with trample and ..." (CR 111.1).
fn create_the_storm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ELEMENTAL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_the_storm),
    ways: &[flashback::way(cost("{6}{R}"), "Flashback {6}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::SEIZE_THE_STORM
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL];
