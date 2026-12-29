use cantrip_api::*;
use cantrip_mechanics::{effects, replacements};
use cantrip_oracle as oracle;

/// "All creatures lose trample until end of turn" (CR 611.2c: those on the battlefield now). "If a creature would deal combat damage to a
/// creature this turn, it deals double that damage to that creature instead" (CR 614.1a): any creature, one that enters later too.
fn blind_fury(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_where_lose_until_end_of_turn(g, item, Keywords::of(&[Keyword::Trample]), |_| true);
    g.end_sentence();
    replacements::make_replacement_this_turn(g, item)
}

fn combat_damage_by_a_creature_to_a_creature(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.combat
        && q.chars(d.source).is(CardType::Creature)
        && d.target.object().is_some_and(|dealt_to| q.chars(dealt_to).is(CardType::Creature)))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], blind_fury),
    granted_replacements: &[granted_replacement(
        ReplacementKind::Damage,
        combat_damage_by_a_creature_to_a_creature,
        replacements::it_deals_double_that_damage,
        "deals double that damage to that creature instead",
    )
    .text("If a creature would deal combat damage to a creature this turn, it deals double that damage to that creature instead.")],
    ..oracle::BLIND_FURY
};
