use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, protection, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent loses life equal to the number of Vampires you control. You gain life equal
/// to the life lost this way." The Vampires are counted as the ability resolves (CR 608.2h; the Bloodwitch itself counts
/// if the ability's controller still controls it), any permanent of the subtype, read through the words of this card's
/// text (CR 612); every opponent loses that much together and you gain the total actually lost (CR 119.3).
fn drain_vampires(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    let x = permanents_with_subtype_you_control(g, item.controller, vampire) as i32;
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::White as u8 }>("Protection from white")],
    abilities: &[triggered(
        THIS_ENTERS,
        drain_vampires,
        "When this creature enters, each opponent loses life equal to the number of Vampires you control. You gain life equal to the life lost this way.",
    )],
    ..oracle::MALAKIR_BLOODWITCH
};
