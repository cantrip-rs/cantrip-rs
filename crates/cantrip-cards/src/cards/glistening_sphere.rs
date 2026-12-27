use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

/// "Corrupted" (CR 207.2c): an ability word that only tags the ability below. An opponent has three or more poison
/// counters (CR 122.1), read as the ability is activated; without one it can't be activated (CR 602.5).
fn an_opponent_has_three_or_more_poison(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|opponent| q.state().player(opponent).poison() >= 3)
}

/// "This artifact enters tapped. When this artifact enters, proliferate." (CR 614.1d, 603.6a) The proliferate takes no target.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::proliferate, "When this artifact enters, proliferate."),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        mana_ability(
            TAP,
            add_any_color(3),
            "Corrupted \u{2014} {T}: Add three mana of any one color. Activate only if an opponent has three or more poison counters.",
        )
        .condition(an_opponent_has_three_or_more_poison),
    ],
    ..oracle::GLISTENING_SPHERE
};
