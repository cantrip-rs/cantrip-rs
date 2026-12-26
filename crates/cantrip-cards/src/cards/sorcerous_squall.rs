use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Target opponent mills nine cards, then you may cast an instant or sorcery spell from that player's graveyard without paying its mana
/// cost. If that spell would be put into a graveyard, exile it instead." (CR 701.17, 608.2g, 118.9, 614.1a): any such card there, milled
/// now or before, judged by the spell it would be (CR 709.3a), cast as this resolves whatever its timing. A cast given up is none.
fn mill_nine_then_cast_one_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    g.mill(opponent, 9);
    let cards: Vec<ObjectId> = g.state().graveyard_cards(opponent).collect();
    let terms = CastTerms { instead: Some(ManaCost::ZERO), exile_instead: ExileInstead::Spell, ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &cards, 1, terms, |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        spell.is(CardType::Instant) || spell.is(CardType::Sorcery)
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], mill_nine_then_cast_one_free),
    ..oracle::SORCEROUS_SQUALL
};
