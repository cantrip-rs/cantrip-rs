use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Player or battle" (CR 115.1, 310.1).
fn player_or_battle(q: &dyn Query, _: &Asker, t: Target) -> bool {
    match t {
        Target::Player(_) => true,
        Target::Object(id) => q.is_on_battlefield(id) && q.chars(id).is(CardType::Battle),
        _ => false,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::damage_first_target::<2>, "{T}: This creature deals 2 damage to target player or battle.")
        .targets(&[target(player_or_battle)])],
    ..oracle::ONAKKE_JAVELINEER
};
