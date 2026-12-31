use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_oracle as oracle;

/// "Legendary Wizards you control", the count that doubles the mana value limit (CR 205.3m, 205.4a): the permanents you control
/// that are legendary and have the Wizard creature type, the type word read through the words of Gandalf's text (CR 612.2).
fn legendary_wizards_you_control(q: &dyn Query, you: PlayerId, source: ObjectId) -> u32 {
    let wizard = q.words(source).subtype(Subtype::Wizard);
    q.state().battlefield().iter().filter(|&&id| q.controller(id) == you && q.chars(id).supertypes.legendary && q.chars(id).has_subtype(wizard)).count() as u32
}

/// "At the beginning of combat on your turn, you may cast an instant or sorcery spell with mana value X or less from your hand
/// without paying its mana cost, where X is twice the number of legendary Wizards you control." The spell is cast as the trigger
/// resolves, its timing waived (CR 608.2g), for no mana (CR 118.9), and judged by its mana value (CR 202.3). X is counted as the
/// trigger resolves, so the limit is read at that time, not when the trigger was put on the stack.
fn may_cast_instant_or_sorcery_of_twice_the_legendary_wizards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let source = item.object;
    choose::may_cast_from_hand_free(g, you, source, "instant or sorcery spell", |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        let limit = 2 * legendary_wizards_you_control(&*g, you, source);
        (spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && way.mana_value <= limit
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        may_cast_instant_or_sorcery_of_twice_the_legendary_wizards,
        "At the beginning of combat on your turn, you may cast an instant or sorcery spell with mana value X or less from your hand without paying its mana cost, where X is twice the number of legendary Wizards you control.",
    )],
    ..oracle::GANDALF_PARTY_GUEST
};
