use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, mill four cards. You may cast an instant or sorcery spell from your graveyard with mana value 4
/// or less without paying its mana cost. If that spell would be put into your graveyard, exile it instead." The four cards are
/// milled first, so one of them may be cast (CR 701.17a, 608.2g). Nothing is targeted: the spell is chosen as the ability resolves,
/// from the graveyard as it is then, and nothing is asked when no card there qualifies (`choose::cast_up_to_among`, as Bilbo does).
fn mill_four_then_may_cast_an_instant_or_sorcery_for_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.mill(you, 4);
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    choose::cast_up_to_among(
        g,
        you,
        item.object,
        Purpose::CastFree,
        &graveyard,
        1,
        CastTerms { instead: Some(ManaCost::ZERO), exile_instead: ExileInstead::Spell, ..CastTerms::default() },
        |g, card, w| {
            let spell = g.chars_as_cast(card, w.way, you);
            (spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && w.mana_value <= 4
        },
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        mill_four_then_may_cast_an_instant_or_sorcery_for_free,
        "Whenever this creature attacks, mill four cards. You may cast an instant or sorcery spell from your graveyard with mana value 4 or less without paying its mana cost. If that spell would be put into your graveyard, exile it instead.",
    )],
    ..oracle::DIVINER_OF_MIST
};
