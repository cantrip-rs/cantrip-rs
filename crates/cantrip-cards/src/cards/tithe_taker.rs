use cantrip_api::*;
use cantrip_mechanics::{afterlife, tokens};
use cantrip_oracle as oracle;

/// "During your turn, spells your opponents cast cost {1} more to cast and abilities your opponents activate cost {1} more to activate
/// unless they're mana abilities" (CR 601.2f, 602.2b, 605.1a). An ability of a player's own, no permanent's, is one they activate
/// too; a special action is no activated ability (CR 116.1).
fn tax(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let you = q.controller(source);
    if q.state().turn.active != you || player == you {
        return CostDelta::NONE;
    }
    match costed {
        Costed::Spell(_) => CostDelta::more(1),
        Costed::Ability(_, ability, _) | Costed::PlayerAbility(_, ability, _) => match q.activated_ability(ability) {
            Some(def) if !def.is_mana_ability() => CostDelta::more(1),
            _ => CostDelta::NONE,
        },
        Costed::SpecialAction(..) => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[afterlife::trigger::<1>("Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with flying.)")],
    cost_changes: &[tax],
    ..oracle::TITHE_TAKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
