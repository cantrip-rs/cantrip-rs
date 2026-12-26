use cantrip_api::*;
use cantrip_mechanics::{flashback, replacements};
use cantrip_oracle as oracle;

fn damage_you_deal_to_an_opponent_or_their_permanent(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    replacements::damage_you_deal_to_an_opponent_or_their_permanent(q, asker, proposal)
}

fn triple(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    replacements::triple_that_damage(q, asker, proposal);
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], replacements::damage_cant_be_prevented_and_is_replaced_this_turn),
    ways: &[flashback::way(cost("{4}{R}{R}{R}"), "Flashback {4}{R}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, damage_you_deal_to_an_opponent_or_their_permanent, triple, "deals triple that damage instead")
        .text("If a source you control would deal damage this turn to an opponent or a permanent an opponent controls, it deals triple that damage instead.")],
    ..oracle::ISENGARD_UNLEASHED
};
