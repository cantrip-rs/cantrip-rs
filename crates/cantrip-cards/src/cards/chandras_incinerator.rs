use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {X} less to cast, where X is the total amount of noncombat damage dealt to your opponents this turn."
/// (CR 601.2f, 118.7a, 120.2): the damage dealt, from any source, an opponent who has left the game included (the official
/// ruling); only generic mana is reduced.
fn less_by_noncombat_damage(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let total: u32 = q
        .history()
        .damage_dealt()
        .filter(|d| !d.combat && matches!(d.target, Target::Player(p) if q.state().opponents_ever(player).any(|o| o == p)))
        .map(|d| d.amount)
        .sum();
    CostDelta::less(total)
}

/// "Target creature or planeswalker that player controls": the opponent dealt the damage, the trigger's subject.
fn creature_or_planeswalker_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let c = q.chars(id);
    targets::controlled_by_that_player(q, id) && (c.is(CardType::Creature) || c.is(CardType::Planeswalker))
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_by_noncombat_damage],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::source_you_control_deals_noncombat_damage_to_an_opponent),
        effects::this_deals_that_much_damage_to_target,
        "Whenever a source you control deals noncombat damage to an opponent, this creature deals that much damage to target creature or planeswalker that player controls.",
    )
    .targets(&[target(creature_or_planeswalker_that_player_controls)])
    .damage_amount()],
    ..oracle::CHANDRAS_INCINERATOR
};
