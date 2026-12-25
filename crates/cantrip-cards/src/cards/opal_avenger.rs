use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_oracle as oracle;

/// "When you have 10 or less life" (CR 603.8), a state.
fn you_have_10_or_less_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life <= 10
}

pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(
        you_have_10_or_less_life,
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(3, 5, &[Subtype::Soldier])),
        "When you have 10 or less life, if this permanent is an enchantment, it becomes a 3/5 Soldier creature.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::OPAL_AVENGER
};
