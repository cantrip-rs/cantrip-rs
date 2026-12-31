use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if an opponent controls a green permanent." (CR 601.2f, 118.7a): judged as the total
/// cost is determined, on the permanents the opponents control then; only generic mana is reduced. Green is a word of this
/// card's text (CR 612.2).
fn cheaper_if_an_opponent_controls_a_green_permanent(q: &dyn Query, source: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let green = q.words(source).color(Color::Green);
    let any = q.state().opponents(player).any(|opponent| q.permanents_of(opponent).into_iter().any(|id| q.chars(id).colors.has(green)));
    if any { CostDelta::less(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cheaper_if_an_opponent_controls_a_green_permanent],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::draw_a_card,
        "Whenever this creature deals combat damage to a player, draw a card.",
    )],
    ..oracle::OAKHAME_ADVERSARY
};
