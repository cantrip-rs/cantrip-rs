use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever this creature attacks a battle" (CR 508.3a): this creature is declared as an attacker, and what it is attacking is a battle
/// (CR 508.1b).
fn this_attacks_a_battle(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Object(battle), .. } if *attacker == source && q.chars(*battle).is(CardType::Battle) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, this_attacks_a_battle),
        effects::this_gets::<1, 1>,
        "Whenever this creature attacks a battle, it gets +1/+1 until end of turn.",
    )],
    ..oracle::THRASHING_FRONTLINER
};
