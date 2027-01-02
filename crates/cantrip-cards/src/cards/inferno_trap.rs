use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "If you've been dealt damage by two or more creatures this turn" (CR 118.9, 120.3): the distinct creatures that dealt damage to
/// the caster this turn, each a permanent that was a creature as it dealt the damage (CR 109.2, 608.2h), not a creature card
/// discarded for its ability. A creature that dealt damage twice is one; damage that was prevented was not dealt (CR 615.6).
fn you_were_dealt_damage_by_two_creatures(q: &dyn Query, asker: &Asker) -> bool {
    let mut creatures: Vec<ObjectId> = Vec::new();
    for dealt in q.history().damage_dealt() {
        let to_you = dealt.target == Target::Player(asker.controller);
        let creature = prevention::is_a_permanent_as_a_source(q, dealt.source) && dealt.chars(q).is(CardType::Creature);
        if to_you && creature && !creatures.contains(&dealt.source) {
            creatures.push(dealt.source);
        }
    }
    creatures.len() >= 2
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target::<4>),
    ways: &[way(cost("{R}"), ZoneKind::Hand, "Pay {R}").condition(you_were_dealt_damage_by_two_creatures)],
    ..oracle::INFERNO_TRAP
};
