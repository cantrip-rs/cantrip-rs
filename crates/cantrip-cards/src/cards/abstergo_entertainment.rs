use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Target historic card from your graveyard" (CR 115.1, 700.6): an artifact, a legendary card or a Saga.
fn historic_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[]) && matches!(t, Target::Object(card) if triggers::is_historic(q, card))
}

/// "Return up to one target historic card from your graveyard to your hand, then exile all graveyards." (CR 608.2c): the
/// return first, then every graveyard, this land already in exile as its cost (CR 118.3). With a target that has become
/// illegal the whole ability does not resolve (CR 608.2b, the ruling).
fn return_it_then_exile_all_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    effects::exile_all_graveyards(g);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        lands::ANY_COLOR_FOR_ONE,
        ability(
            cost("{3}, {T}").and(EXILE_THIS),
            return_it_then_exile_all_graveyards,
            "{3}, {T}, Exile this land: Return up to one target historic card from your graveyard to your hand, then exile all graveyards.",
        )
        .targets(&[target(historic_card_in_your_graveyard).between(0, 1)]),
    ],
    ..oracle::ABSTERGO_ENTERTAINMENT
};
