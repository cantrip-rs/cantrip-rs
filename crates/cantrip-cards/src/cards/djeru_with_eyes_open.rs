use cantrip_api::*;
use cantrip_mechanics::{library, prevention, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a planeswalker card?",
    "Reveal it, put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "When Djeru enters, you may search your library for a planeswalker card, reveal it, put it into your hand, then shuffle"
/// (CR 701.23): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, select::PLANESWALKER_CARD)
}

/// "Damage that would be dealt to a planeswalker you control" (CR 615.1, 604.1), as a static ability's `PreventionDef::applies`:
/// damage of any kind and from any source to a permanent that is a planeswalker under the ability's controller's control as it
/// would be dealt. Only Djeru prints it, so it stays here rather than in `cantrip-mechanics`.
fn damage_to_planeswalker_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Planeswalker) && q.controller(id) == asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When Djeru enters, you may search your library for a planeswalker card, reveal it, put it into your hand, then shuffle.",
    )],
    preventions: &[PreventionDef {
        hint: "prevents 1 of the damage",
        applies: damage_to_planeswalker_you_control,
        amount: PreventionAmount::Specific(prevention::prevent_this_many::<1>),
        then: None,
    }],
    ..oracle::DJERU_WITH_EYES_OPEN
};
