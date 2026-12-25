use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_oracle as oracle;

/// "When an opponent has 10 or less life" (CR 603.8, 102.2), a state: any one of them.
fn an_opponent_has_10_or_less_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|p| q.state().player(p).life <= 10)
}

pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(
        an_opponent_has_10_or_less_life,
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(3, 2, &[Subtype::Jackal])),
        "When an opponent has 10 or less life, if this permanent is an enchantment, it becomes a 3/2 Jackal creature.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::LURKING_JACKALS
};
