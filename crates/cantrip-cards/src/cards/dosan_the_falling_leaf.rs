use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Players can cast spells only during their own turns" (CR 101.2, 601.3): every player, Dosan's controller included, from any
/// zone. Playing a land is not casting a spell (CR 305.1), and abilities are not spells, so neither is asked.
fn only_during_the_casters_own_turn(q: &dyn Query, _: &Asker, caster: PlayerId, _from: Zone) -> bool {
    q.state().turn.active == caster
}

pub static CARD: CardDef = CardDef {
    cast_rules: &[only_during_the_casters_own_turn],
    ..oracle::DOSAN_THE_FALLING_LEAF
};
