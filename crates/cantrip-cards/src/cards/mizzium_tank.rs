use cantrip_api::*;
use cantrip_mechanics::crew::{becomes_a_creature, crew};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, this Vehicle becomes an artifact creature and gets +1/+1 until end of turn" (CR 603.2,
/// 613.1d, 613.4c): the creature type and the bonus are one instruction from this ability's source, which does nothing once it has
/// left the battlefield (CR 400.7).
fn becomes_a_creature_and_gets_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        becomes_a_creature(g, item)?;
        effects::this_gets::<1, 1>(g, item)
    })
}

/// Trample is printed. Crew 1 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            becomes_a_creature_and_gets_plus_one,
            "Whenever you cast a noncreature spell, this Vehicle becomes an artifact creature and gets +1/+1 until end of turn.",
        ),
        crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::MIZZIUM_TANK
};
