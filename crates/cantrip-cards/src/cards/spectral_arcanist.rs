use cantrip_api::*;
use cantrip_mechanics::{choose, permanents_with_subtype_you_control, triggers};
use cantrip_oracle as oracle;

/// "You may cast an instant or sorcery spell with mana value less than or equal to the number of Spirits you control from a graveyard
/// without paying its mana cost. If that spell would be put into a graveyard, exile it instead" (CR 608.2g, 118.9, 614.1a): no target;
/// the card is chosen from any graveyard and cast as this resolves, the Spirits counted then. The spell the card would be is what is
/// judged (CR 601.3e), its X 0 (CR 107.3b).
fn may_cast_a_spell_from_a_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let spirit = g.words(item.object).subtype(Subtype::Spirit);
    let spirits = permanents_with_subtype_you_control(&*g, you, spirit) as u32;
    let players = g.state().players.len();
    let cards: Vec<ObjectId> = (0..players).flat_map(|p| g.state().graveyard_cards(PlayerId(p as u8))).collect();
    let terms = CastTerms { instead: Some(ManaCost::ZERO), exile_instead: ExileInstead::Spell, ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &cards, 1, terms, |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        (spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && way.mana_value <= spirits
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_cast_a_spell_from_a_graveyard,
        "When this creature enters, you may cast an instant or sorcery spell with mana value less than or equal to the number of Spirits you control from a graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.",
    )],
    ..oracle::SPECTRAL_ARCANIST
};
