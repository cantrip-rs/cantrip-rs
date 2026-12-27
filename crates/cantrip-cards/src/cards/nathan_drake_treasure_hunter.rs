use cantrip_api::*;
use cantrip_mechanics::{choose, library, triggers};
use cantrip_oracle as oracle;

/// "You may spend mana as though it were mana of any color to cast spells you don't own or to activate abilities of permanents you control
/// but don't own" (CR 609.4b, 108.3). A permanent is asked as it was when the activation began (CR 602.2a, 113.7a), as for Agatha's Soul
/// Cauldron.
fn spells_and_permanents_you_dont_own(q: &dyn Query, asker: &Asker, spending: &SpendingAsked) -> AnyMana {
    let you = asker.controller;
    let Some(source) = spending.source.filter(|&source| spending.player == you && q.obj(source).owner != you) else { return AnyMana::No };
    match spending.purpose {
        SpendingFor::Casting => AnyMana::Color,
        SpendingFor::Activating(ManaPayment::Ability { on_battlefield: true, .. }, _) if q.controller(source) == you => AnyMana::Color,
        _ => AnyMana::No,
    }
}

/// "Exile the top card of each player's library. You may cast a spell from among those cards." (CR 608.2g): one of them, as the ability
/// resolves, for its costs.
fn exile_top_of_each_library_and_cast_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tops = library::top_card_of_each_library(g);
    let exiled: Vec<ObjectId> = g.exile_all(&tops).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.end_sentence();
    choose::cast_up_to_among(g, item.controller, item.object, Purpose::Cast, &exiled, 1, CastTerms::default(), |_, _, _| true)
}

/// First strike is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        exile_top_of_each_library_and_cast_one,
        "Whenever Nathan Drake attacks, exile the top card of each player's library. You may cast a spell from among those cards.",
    )],
    spend_any_mana: &[spells_and_permanents_you_dont_own],
    ..oracle::NATHAN_DRAKE_TREASURE_HUNTER
};
