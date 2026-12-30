use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "If an opponent controls seven or more lands, this spell costs {6} less to cast." (CR 601.2f, 118.7): one opponent with seven of
/// their own; lands of two opponents aren't added up. The mana value stays 8.
fn less_against_seven_lands(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let lands = |opponent: PlayerId| q.permanents_of(opponent).into_iter().filter(|&id| q.chars(id).is(CardType::Land)).count();
    if q.state().opponents(player).any(|opponent| lands(opponent) >= 7) { CostDelta::less(6) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_against_seven_lands],
    abilities: &[ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn.")],
    ..oracle::AVATAR_OF_FURY
};
