use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures with flying can't attack ..." (CR 508.1c): whoever controls them and whatever they would attack.
fn flyers_cant_attack(q: &dyn Query, _: &Asker, attacker: ObjectId, _: Target) -> bool {
    !q.chars(attacker).has(Keyword::Flying)
}

/// "... or block" (CR 509.1b), whatever is attacking.
fn flyers_cant_block(q: &dyn Query, _: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    !q.chars(blocker).has(Keyword::Flying)
}

/// "... and their activated abilities with {T} in their costs can't be activated" (CR 602.5): mana abilities too (CR 605.1a), of
/// creatures on the battlefield only (CR 109.2). Tapping a creature for a cost that has no {T}, as crew's, is not stopped.
fn flyers_cant_use_tap_abilities(q: &dyn Query, _: &Asker, _: PlayerId, source: ObjectId, ability: &ActivatedDef) -> bool {
    let flyer = q.is_on_battlefield(source) && q.chars(source).is(CardType::Creature) && q.chars(source).has(Keyword::Flying);
    !flyer || !ability.cost.taps()
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[flyers_cant_attack],
    block_rules: &[flyers_cant_block],
    activation_rules: &[flyers_cant_use_tap_abilities],
    ..oracle::KATABATIC_WINDS
};
