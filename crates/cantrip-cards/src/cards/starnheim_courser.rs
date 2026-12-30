use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Artifact and enchantment spells you cast cost {1} less to cast" (CR 601.2f, 118.7a): a spell that is both is reduced
/// once; the generic mana only.
fn artifact_and_enchantment_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    let chars = q.chars(spell);
    if player == q.controller(source) && (chars.is(CardType::Artifact) || chars.is(CardType::Enchantment)) {
        CostDelta::less(1)
    } else {
        CostDelta::NONE
    }
}

/// Flying is a core keyword.
pub static CARD: CardDef = CardDef { cost_changes: &[artifact_and_enchantment_spells_cost_less], ..oracle::STARNHEIM_COURSER };
