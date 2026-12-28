use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {X} less to cast, where X is the total mana value of Dragons you control." (CR 601.2f, 118.7a, 202.3): every
/// Dragon permanent you control, the mana values added up as the total cost is determined, off the generic mana only.
fn less_by_your_dragons(q: &dyn Query, source: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let dragon = q.words(source).subtype(Subtype::Dragon);
    CostDelta::less(q.permanents_of(player).into_iter().filter(|&id| q.chars(id).has_subtype(dragon)).map(|id| q.mana_value(id)).sum())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_by_your_dragons],
    abilities: &[ability(
        cost("{2}{G}").and(Cost::sacrifice(1, targets::filters::land)),
        effects::return_this_to_hand,
        "{2}{G}, Sacrifice a land: Return this card from your graveyard to your hand.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::EARTHQUAKE_DRAGON
};
