use cantrip_api::*;
use cantrip_mechanics::{choose, select, statics, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "All cards you own in exile with cage counters on them" (CR 406.1, 122.1), "you" being Mairsil's controller: those this Mairsil exiled,
/// an earlier one did, or anything else put a cage counter on.
fn caged_cards(state: &GameState, you: PlayerId) -> Vec<ObjectId> {
    state.zone(Zone::exile(you)).iter().copied().filter(|&card| state.obj(card).counters(CounterKind::Cage) > 0).collect()
}

/// "Mairsil has all activated abilities of [those] cards" (CR 613.1f, 602.1): each its own, so that Mairsil is its source and an ability
/// that names its card means Mairsil (the rulings).
fn caged_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let cards: Vec<_> = caged_cards(view.state(), view.controller(source)).into_iter().map(|c| (c, view.state().obj(c).card)).collect();
    statics::grant_activated_abilities_from(view, &cards, chars);
}

/// "You may activate each of those abilities only once each turn." (CR 602.5b): Mairsil has one instance of `ability` for each caged card
/// that gives it - prints it, or as a land with a basic land type has that type's mana ability (CR 305.6), which no card prints.
fn once_each_turn(q: &dyn Query, mairsil: ObjectId, ability: AbilityRef) -> usize {
    let intrinsic = ability.card == q.card_table().intrinsic;
    caged_cards(q.state(), q.controller(mairsil))
        .into_iter()
        .filter(|&card| q.obj(card).card == ability.card || intrinsic && q.chars(card).is(CardType::Land))
        .count()
}

/// "You may exile an artifact or creature card from your hand or graveyard and put a cage counter on it." (CR 608.2d): nothing is targeted.
fn may_cage_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut shown = g.hand_of(you).to_vec();
    shown.extend(g.state().graveyard_cards(you));
    let rule = select::Selection::of(select::up_to(1), &[select::ARTIFACT_OR_CREATURE]).called("artifact or creature card");
    let chosen = choose::select(g, you, item.object, Purpose::Exile, shown, rule)?;
    let caged: Vec<(ObjectId, CounterKind, i32)> =
        g.exile_all(&chosen).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).map(|card| (card, CounterKind::Cage, 1)).collect();
    g.add_counters_together(&caged);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_cage_a_card,
        "When Mairsil enters, you may exile an artifact or creature card from your hand or graveyard and put a cage counter on it.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        caged_abilities,
        "Mairsil has all activated abilities of all cards you own in exile with cage counters on them. You may activate each of those abilities only once each turn.",
    )],
    granted_once_each_turn: Some(once_each_turn),
    ..oracle::MAIRSIL_THE_PRETENDER
};
