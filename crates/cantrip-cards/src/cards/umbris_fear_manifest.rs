use cantrip_api::*;
use cantrip_mechanics::triggers::this_or_another_of_subtype_you_control_enters;
use cantrip_mechanics::{lands, library, statics::itself, targets};
use cantrip_oracle as oracle;

/// "Umbris gets +1/+1 for each card your opponents own in exile" (CR 613.4c, layer 7c): face-down cards too, whoever exiled
/// them; a token in exile is no card (CR 108.2b).
fn plus_one_per_card_opponents_own_in_exile(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let controller = state.obj(source).controller;
    let n = state
        .opponents(controller)
        .flat_map(|p| state.zone(Zone::exile(p)).iter())
        .filter(|&&card| !state.obj(card).token)
        .count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Whenever Umbris or another Nightmare or Horror you control enters" (CR 603.6a): once for a permanent that is both.
fn a_nightmare_or_horror_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Nightmare) }>(q, me, event)
        .or_else(|| this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Horror) }>(q, me, event))
}

/// "Target opponent exiles cards from the top of their library until they exile a land card" (CR 701.13a): a library with no
/// land is exiled whole.
fn target_opponent_exiles_until_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    library::exile_until(g, opponent, None, &|q, card| q.chars(card).is(CardType::Land));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_one_per_card_opponents_own_in_exile,
        "Umbris gets +1/+1 for each card your opponents own in exile.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_nightmare_or_horror_enters),
        target_opponent_exiles_until_a_land,
        "Whenever Umbris or another Nightmare or Horror you control enters, target opponent exiles cards from the top of their library until they exile a land card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::UMBRIS_FEAR_MANIFEST
};
