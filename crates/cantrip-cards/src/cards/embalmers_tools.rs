use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Activated abilities of creature cards in your graveyard cost {1} less to activate." (CR 601.2f, 602.2b, 118.7a): any activated
/// ability of a creature card while it is in the graveyard of this artifact's controller (embalm, unearth, scavenge). Only
/// generic mana comes off.
fn creature_card_abilities_in_your_graveyard_cost_one_less(q: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(card, ..) = costed else { return CostDelta::NONE };
    if q.obj(card).zone == Zone::graveyard(q.controller(source)) && q.chars(card).is(CardType::Creature) {
        CostDelta::less(1)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[creature_card_abilities_in_your_graveyard_cost_one_less],
    abilities: &[ability(
        Cost::tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>),
        effects::target_player_mills::<1>,
        "Tap an untapped Zombie you control: Target player mills a card.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::EMBALMERS_TOOLS
};
