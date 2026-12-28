use cantrip_api::*;
use cantrip_mechanics::{graveyards, triggers};
use cantrip_oracle as oracle;

/// "Spells you cast cost {1} less to cast for each card type they share with cards exiled with this creature" (CR 601.2f,
/// 118.7a, 205.2a, 607.2a): one for each card type that both the spell, as it is cast, and some card exiled with this creature
/// have, however many cards have it (the ruling). Only generic mana is reduced.
fn less_for_each_shared_type(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player != q.controller(source) {
        return CostDelta::NONE;
    }
    let exiled = q.exiled_with(q.text_linked(source));
    let spell = q.chars(spell);
    let shared = CardType::ALL.into_iter().filter(|&t| spell.is(t) && exiled.iter().any(|&card| q.chars(card).is(t))).count();
    CostDelta::less(shared as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        graveyards::exile_a_card_from_a_graveyard_with_this,
        "Whenever this creature enters or attacks, exile a card from a graveyard.",
    )],
    cost_changes: &[less_for_each_shared_type],
    ..oracle::CEMETERY_PROWLER
};
