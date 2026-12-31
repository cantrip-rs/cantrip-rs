use cantrip_api::*;
use cantrip_mechanics::{boast, tokens};
use cantrip_oracle as oracle;

/// "Boast abilities you activate cost {1} less to activate for each Dragon you control." (CR 601.2f, 602.2b, 702.142b): every boast
/// ability this creature's controller activates, its own included, and every Dragon permanent they control, the creature type a word of
/// this text (CR 612.2). Only the generic part of the cost is reduced (CR 118.7a).
fn boasts_cost_one_less_for_each_dragon(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(_, ability, _) = costed else { return CostDelta::NONE };
    if player != q.controller(source) || !q.activated_ability(ability).is_some_and(|d| d.boast) {
        return CostDelta::NONE;
    }
    let dragon = q.words(source).subtype(Subtype::Dragon);
    CostDelta::less(q.permanents_of(player).into_iter().filter(|&id| q.chars(id).has_subtype(dragon)).count() as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {4}{R}: Create a 5/5 red Dragon creature token with flying. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{4}{R}"),
        &[],
        tokens::create_a_dragon_5_5,
    )],
    cost_changes: &[boasts_cost_one_less_for_each_dragon],
    ..oracle::DRAGONKIN_BERSERKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_5_5];
