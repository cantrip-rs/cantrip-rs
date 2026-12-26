use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Cone of Cold — When this creature enters, choose target creature an opponent controls, then roll a d20." 1—9 tap that creature;
/// 10—20 tap it and it doesn't untap during its controller's next untap step.
fn cone_of_cold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    match g.roll_die(item.controller, 20).result {
        1..=9 => g.tap_together(&creatures),
        10..=20 => effects::tap_these_and_keep_them_tapped(g, item, &creatures),
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        cone_of_cold,
        "Cone of Cold \u{2014} When this creature enters, choose target creature an opponent controls, then roll a d20. 1\u{2014}9 | Tap that creature. 10\u{2014}20 | Tap that creature. It doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::SCION_OF_STYGIA
};
