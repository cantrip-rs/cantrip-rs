use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// The intervening "if you control the artifact with the greatest mana value or tied for the greatest mana value"
/// (CR 603.4): the greatest among all artifacts on the battlefield (ruling 2016-09-20), as the layers make them and by
/// `Query::mana_value` (an {X} in a cost counts as 0 off the stack, CR 202.3e). Checked as the upkeep begins and as the ability resolves.
fn control_the_greatest_artifact(q: &dyn Query, asker: &Asker) -> bool {
    let artifacts: Vec<ObjectId> = q.state().battlefield().iter().copied().filter(|&id| q.chars(id).is(CardType::Artifact)).collect();
    let Some(greatest) = artifacts.iter().map(|&id| q.mana_value(id)).max() else { return false };
    artifacts.iter().any(|&id| q.mana_value(id) == greatest && q.controller(id) == asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        |g, item| effects::draw(g, item, 1),
        "At the beginning of your upkeep, if you control the artifact with the greatest mana value or tied for the greatest mana value, draw a card.",
    )
    .condition(control_the_greatest_artifact)],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_artifacts,
        statics::have_hexproof,
        "Artifacts you control have hexproof.",
    )],
    ..oracle::PADEEM_CONSUL_OF_INNOVATION
};
