use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// The five card types Cloud Key offers, words of its text.
const TYPES: &[&str] = &["Artifact", "Creature", "Enchantment", "Instant", "Sorcery"];

/// "As this artifact enters, choose artifact, creature, enchantment, instant, or sorcery." (CR 614.12a, 607.2d): asked of its
/// controller however it enters, and kept on the permanent as its chosen option. A copy makes its own choice (CR 707.6).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..TYPES.len() as u8)
}

/// "Spells you cast of the chosen type cost {1} less to cast." (CR 601.2f, 118.7a): its controller's spells, judged on the
/// spell's card types as it is being cast (CR 601.2a, 716.3b: the face or way chosen), so a spell of several types is of each;
/// only generic mana is taken off (ruling 2021-03-19).
fn chosen_type_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player != q.controller(source) {
        return CostDelta::NONE;
    }
    // A cost change of its own text: asked as that text (CR 607.2d); with no type chosen for it, nothing is of it (CR 607.5a).
    let asker = q.rule_asker(source, player, &CARD, RuleList::CostChanges, 0);
    match choose::chosen_card_type(q, &asker) {
        Some(chosen) if q.chars(spell).is(chosen) => CostDelta::less(1),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: TYPES,
    cost_changes: &[chosen_type_spells_cost_less],
    ..oracle::CLOUD_KEY
};
