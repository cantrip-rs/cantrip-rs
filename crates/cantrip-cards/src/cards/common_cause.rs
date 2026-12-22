use cantrip_api::*;
use cantrip_mechanics::statics::{nonartifact_creatures, plus_pt};
use cantrip_oracle as oracle;

/// "Nonartifact creatures ... as long as they all share a color" (CR 105.2): one color that every nonartifact creature on the
/// battlefield is, whoever controls it. Others it is as well do no harm (the ruling), and a colorless one shares none.
fn nonartifact_creatures_sharing_a_color(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    nonartifact_creatures(q, source, affected, so_far) && {
        let creatures: Vec<Chars> = q
            .state()
            .battlefield()
            .iter()
            .map(|&id| q.chars(id))
            .filter(|c| c.is(CardType::Creature) && !c.is(CardType::Artifact))
            .collect();
        so_far.colors.iter().any(|color| creatures.iter().all(|c| c.colors.has(color)))
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        nonartifact_creatures_sharing_a_color,
        plus_pt::<2, 2>,
        "Nonartifact creatures get +2/+2 as long as they all share a color.",
    )],
    ..oracle::COMMON_CAUSE
};
