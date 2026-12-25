use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you activate an ability of an artifact, if it isn't a mana ability" (CR 602.2, 605.1a): of an artifact on the
/// battlefield (CR 109.2) once the costs are paid, so not one sacrificed for the cost (the rulings).
fn you_activate_an_artifacts_nonmana_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (object, ..) = triggers::activation(q, event)?;
    let artifact = targets::permanent(q, object) && q.chars(object).is(CardType::Artifact);
    artifact.then(|| triggers::you_activate_a_nonmana_ability(q, me, event)).flatten()
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ABILITY_ACTIVATED, you_activate_an_artifacts_nonmana_ability),
        |g, item| copy::may_pay_to_copy_the_activated_ability(g, item, cost("{R}")),
        "Whenever you activate an ability of an artifact, if it isn't a mana ability, you may pay {R}. If you do, copy that ability. You may choose new targets for the copy.",
    )],
    ..oracle::KURKESH_ONAKKE_ANCIENT
};
