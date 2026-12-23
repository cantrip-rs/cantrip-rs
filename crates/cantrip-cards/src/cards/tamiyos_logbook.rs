use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each other artifact you control." (CR 601.2f, 602.2b): generic mana, read as
/// the ability is activated. "Other" leaves out the Logbook itself, artifact or not, and only generic mana is reduced (CR 118.7a): {U} is always paid.
fn less_per_other_artifact(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let others = q.permanents_of(asker.controller).into_iter().filter(|&id| id != asker.source && q.chars(id).is(CardType::Artifact)).count();
    CostDelta::less(others as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}{U}, {T}"), |g, item| effects::draw(g, item, 1), "{5}{U}, {T}: Draw a card. This ability costs {1} less to activate for each other artifact you control.")
        .cost_change(less_per_other_artifact)],
    ..oracle::TAMIYOS_LOGBOOK
};
