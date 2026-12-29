use cantrip_api::*;
use cantrip_mechanics::{effects, replacements};
use cantrip_oracle as oracle;

/// "If any source would deal 1 or more damage to a permanent or player this turn, it deals 2 damage to that permanent or player instead"
/// (CR 611.2a, 614.1a): a replacement effect until the turn ends. "Draw a card."
fn equal_treatment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    replacements::make_replacement_this_turn(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

fn one_or_more_damage(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.amount >= 1)
}

fn two_damage_instead(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    replacements::it_deals_this_much_damage_instead::<2>(q, asker, proposal);
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], equal_treatment),
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, one_or_more_damage, two_damage_instead, "deals 2 damage instead")
        .text("If any source would deal 1 or more damage to a permanent or player this turn, it deals 2 damage to that permanent or player instead.")],
    ..oracle::EQUAL_TREATMENT
};
