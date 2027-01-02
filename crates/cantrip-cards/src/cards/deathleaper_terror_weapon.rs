use cantrip_api::*;
use cantrip_mechanics::{history, statics};
use cantrip_oracle as oracle;

/// "Creatures you control that entered this turn" (CR 613.1f, 400.7): this creature too, and one that entered before it did; whoever's
/// control it entered under, it is judged by who controls it now. One judged as it would enter
/// (CR 614.12) has entered this turn too.
fn your_creatures_that_entered_this_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && history::this_entered_this_turn(q, affected)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_that_entered_this_turn,
        statics::have_double_strike,
        "Flesh Hooks — Creatures you control that entered this turn have double strike.",
    )],
    ..oracle::DEATHLEAPER_TERROR_WEAPON
};
