use cantrip_api::*;
use cantrip_mechanics::{protection, replacements, triggers};
use cantrip_oracle as oracle;

/// "Black or red", two color words of this card's text (CR 612.2).
fn black_or_red(q: &dyn Query, source: ObjectId, object: ObjectId) -> bool {
    let named = q.words(source).colors(ColorSet::of(Color::Black).with(Color::Red));
    q.chars(object).colors.intersects(named)
}

/// "Exile all cards that are black or red from all graveyards" (CR 406.2): together.
fn exile_black_and_red_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g
        .state()
        .seats()
        .flat_map(|player| g.state().graveyard_cards(player))
        .filter(|&card| black_or_red(g, item.object, card))
        .collect();
    g.exile_all(&cards);
    Ok(())
}

/// "If a black or red permanent, spell, or card not on the battlefield would be put into a graveyard" (CR 614.1a): any object, a token
/// and a copy of a spell too, by the colors it has where it is moving from (the ruling).
fn black_or_red_to_a_graveyard(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Graveyard) && black_or_red(q, asker.source, z.object))
}

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::Black as u8 }>("Protection from black"),
        protection::from::<{ Color::Red as u8 }>("Protection from red"),
    ],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_black_and_red_cards,
        "When this creature enters, exile all cards that are black or red from all graveyards.",
    )],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        black_or_red_to_a_graveyard,
        replacements::exile_instead_apply,
        "exiles a black or red object a graveyard would receive",
    )],
    ..oracle::SANCTIFIER_EN_VEC
};
