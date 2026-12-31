use cantrip_api::*;
use cantrip_mechanics::{effects, hand};
use cantrip_oracle as oracle;

/// "One or fewer cards in hand": the hand of Hazoret's controller as it is now.
fn few_cards(q: &dyn Query, this: ObjectId) -> bool {
    hand::has_one_or_fewer_cards(q, q.controller(this))
}

/// "Hazoret can't attack ... unless you have one or fewer cards in hand." (CR 508.1c): asked as attackers are declared; once
/// declared it stays attacking whatever the hand holds (the ruling).
fn attacks_only_with_few_cards(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    asker.source != attacker || few_cards(q, attacker)
}

/// "Hazoret can't ... block unless you have one or fewer cards in hand." (CR 509.1b).
fn blocks_only_with_few_cards(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    source != blocker || few_cards(q, blocker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}").and(discard_cards(1)),
        effects::damage_each_opponent_n::<2>,
        "{2}{R}, Discard a card: Hazoret deals 2 damage to each opponent.",
    )],
    attack_rules: &[attacks_only_with_few_cards],
    block_rules: &[blocks_only_with_few_cards],
    ..oracle::HAZORET_THE_FERVENT
};
