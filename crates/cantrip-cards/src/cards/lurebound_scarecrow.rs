use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When you control no permanents of the chosen color, sacrifice this creature" (CR 603.8). With no color chosen it never
/// triggers (CR 607.5a).
fn you_control_no_permanents_of_chosen_color(q: &dyn Query, asker: &Asker) -> bool {
    let Some(color) = q.state().chosen_color(q.linked_to(asker)) else { return false };
    !q.state()
        .battlefield()
        .iter()
        .any(|&id| q.controller(id) == asker.controller && q.chars(id).colors.has(color))
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    abilities: &[state_triggered(
        you_control_no_permanents_of_chosen_color,
        effects::sacrifice_self,
        "When you control no permanents of the chosen color, sacrifice this creature.",
    )],
    ..oracle::LUREBOUND_SCARECROW
};
