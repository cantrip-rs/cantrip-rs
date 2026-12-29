use cantrip_api::*;
use cantrip_mechanics::{effects, replacements};
use cantrip_oracle as oracle;

/// "If an instant or sorcery spell of the chosen color would deal damage to you" (CR 112.1, 109.5): a source that is on the stack as a
/// spell, of the color it has there; not a card in another zone, nor an ability's source.
fn damage_to_you_by_a_spell_of_the_chosen_color(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::Damage(d) = proposal else { return false };
    if !replacements::damage_to_you(q, asker, proposal) || !replacements::a_spell_would_deal_damage(q, asker, proposal) {
        return false;
    }
    let spell = q.chars(d.source);
    (spell.is(CardType::Instant) || spell.is(CardType::Sorcery))
        && q.state().chosen_color(q.linked_to(asker)).is_some_and(|chosen| spell.colors.has(chosen))
}

fn dealt_to_its_controller_instead(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    replacements::dealt_to_its_sources_controller_instead(q, asker, asker.source, proposal);
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    replacements: &[replacement(ReplacementKind::Damage, damage_to_you_by_a_spell_of_the_chosen_color, dealt_to_its_controller_instead,
        "If an instant or sorcery spell of the chosen color would deal damage to you, it deals that damage to its controller instead.")],
    ..oracle::HARSH_JUDGMENT
};
