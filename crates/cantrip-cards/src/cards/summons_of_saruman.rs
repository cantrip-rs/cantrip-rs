use cantrip_api::*;
use cantrip_mechanics::{amass, choose, flashback, targets::filters, tokens};
use cantrip_oracle as oracle;

/// "Amass Orcs X. Mill X cards. You may cast an instant or sorcery spell with mana value X or less from among them without paying its mana
/// cost." (CR 701.47a, 701.17, 608.2g, 118.9): X is the one announced or, for the flashback cost, the number of cards exiled (CR 107.3).
/// "Them" are the cards milled, wherever a replacement put them (CR 701.17c); each way to cast one is judged as the spell it would be
/// (CR 601.3e). The spell is cast as this resolves or not at all, and goes to the graveyard as any does.
fn amass_mill_and_may_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, x) = (item.controller, item.x);
    amass::amass(g, you, item.object, &tokens::ORC_ARMY, Subtype::Orc, x as i32)?;
    g.end_sentence();
    let milled = g.mill(you, x);
    g.end_sentence();
    choose::cast_up_to_among(
        g,
        you,
        item.object,
        Purpose::CastFree,
        &milled,
        1,
        CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() },
        |g, card, way| {
            let spell = g.chars_as_cast(card, way.way, you);
            way.mana_value <= x && (spell.is(CardType::Instant) || spell.is(CardType::Sorcery))
        },
    )
}

/// "Flashback - {3}{U}{R}, Exile X cards from your graveyard" (CR 702.34a): Summons of Saruman itself can't be one of them, being on the
/// stack as the cost is paid (CR 601.2a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], amass_mill_and_may_cast),
    ways: &[flashback::way(cost("{3}{U}{R}").and(measured(&pay::chosen::EXILE_FROM_GRAVEYARD, filters::any)), "Flashback—{3}{U}{R}, Exile X cards from your graveyard.")],
    ..oracle::SUMMONS_OF_SARUMAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];
