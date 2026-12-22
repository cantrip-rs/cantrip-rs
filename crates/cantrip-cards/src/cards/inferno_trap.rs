use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If you've been dealt damage by two or more creatures this turn" (CR 118.9, 120.3): the distinct creatures that dealt damage to
/// the caster this turn, each judged as a creature as it dealt the damage (by last-known information, CR 608.2h). A creature that
/// dealt damage twice is one; damage that was prevented was not dealt (CR 615.6).
fn you_were_dealt_damage_by_two_creatures(q: &dyn Query, asker: &Asker) -> bool {
    let mut creatures: Vec<ObjectId> = Vec::new();
    for dealt in q.history().damage_dealt() {
        let to_you = dealt.target == Target::Player(asker.controller);
        if to_you && dealt.chars(q).is(CardType::Creature) && !creatures.contains(&dealt.source) {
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
