use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER};
use cantrip_oracle as oracle;

/// "Creature or planeswalker card in your graveyard that wasn't put there this combat" (CR 115.1): no record of this combat phase
/// (CR 506.1) puts the object into the graveyard, from whatever zone it came. The creatures that died in the same damage were.
fn creature_or_planeswalker_card_not_put_there_this_combat(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature, CardType::Planeswalker])
        && !history::this_combat(q).iter().any(|record| {
            matches!(record.event, Event::ZoneChange { new, to, .. } if t == Target::Object(new) && to.is(ZoneKind::Graveyard))
        })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER,
        effects::return_first_target_to_hand,
        "Whenever Storrev deals combat damage to a player or planeswalker, return to your hand target creature or planeswalker card in your graveyard that wasn't put there this combat.",
    )
    .targets(&[target(creature_or_planeswalker_card_not_put_there_this_combat)])],
    ..oracle::STORREV_DEVKARIN_LICH
};
