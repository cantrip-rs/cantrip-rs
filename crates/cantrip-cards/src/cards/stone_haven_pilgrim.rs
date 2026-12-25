use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "if you control an artifact or enchantment" (CR 603.4): an intervening "if", asked as the attack is declared and again as it resolves.
fn you_control_artifact_or_enchantment(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let c = q.chars(id);
        c.is(CardType::Artifact) || c.is(CardType::Enchantment)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_gets_and_gains_lifelink::<1, 1>,
        "Whenever this creature attacks, if you control an artifact or enchantment, this creature gets +1/+1 and gains lifelink until end of turn.",
    )
    .condition(you_control_artifact_or_enchantment)],
    ..oracle::STONE_HAVEN_PILGRIM
};
