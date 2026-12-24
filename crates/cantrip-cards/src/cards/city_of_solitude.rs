use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Players can cast spells ... only during their own turns" (CR 601.3a, 101.2): a player may cast a spell only while they are the
/// active player, from whatever zone it is cast. Judged on the caster, so an opponent's spell is barred on this turn and the
/// caster's own is not.
fn cast_only_during_own_turn(q: &dyn Query, _: &Asker, caster: PlayerId, _: Zone) -> bool {
    q.state().turn.active == caster
}

/// "... and activate abilities only during their own turns" (CR 602.5, 101.2): a player may activate an ability only while they
/// are the active player. Mana abilities and abilities of cards in a hand or graveyard are activated abilities too, so they are
/// barred as well.
fn activate_only_during_own_turn(q: &dyn Query, _: &Asker, activator: PlayerId, _: ObjectId, _: &ActivatedDef) -> bool {
    q.state().turn.active == activator
}

pub static CARD: CardDef = CardDef {
    cast_rules: &[cast_only_during_own_turn],
    activation_rules: &[activate_only_during_own_turn],
    ..oracle::CITY_OF_SOLITUDE
};
