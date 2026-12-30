use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Artifact and enchantment spells your opponents cast cost {2} more to cast." (CR 601.2f, 118.7): a spell that is either or
/// both, once; on top of whatever cost it is cast for.
fn opponents_artifacts_and_enchantments_cost_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    let chars = q.chars(spell);
    if player != q.controller(source) && (chars.is(CardType::Artifact) || chars.is(CardType::Enchantment)) { CostDelta::more(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[opponents_artifacts_and_enchantments_cost_more],
    // "Sacrifice this enchantment: Destroy target artifact or enchantment." (CR 602.2, 701.8, 701.21a): the sacrifice is the cost.
    abilities: &[ability(SACRIFICE_THIS, effects::destroy_first_target, "Sacrifice this enchantment: Destroy target artifact or enchantment.")
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::AURA_OF_SILENCE
};
