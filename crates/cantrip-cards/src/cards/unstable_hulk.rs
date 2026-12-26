use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "It gets +6/+6 and gains trample until end of turn. You skip your next turn" (CR 608.2c, 614.10): the turn is skipped even if this creature has
/// left the battlefield by then.
fn grow_and_skip_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets_and_gains_trample::<6, 6>(g, item)?;
    g.end_sentence();
    effects::you_skip_your_next_turns::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{R}{R}")), "Morph {3}{R}{R}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        grow_and_skip_your_next_turn,
        "When this creature is turned face up, it gets +6/+6 and gains trample until end of turn. You skip your next turn.",
    )],
    ..oracle::UNSTABLE_HULK
};
