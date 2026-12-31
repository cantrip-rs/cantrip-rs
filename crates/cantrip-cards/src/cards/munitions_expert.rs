use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{damage_target, effects, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("DealDamage", "have {source} deal damage to the target equal to the number of Goblins you control?", "", "Deal damage", "Don't").no_default();

/// "You may have it deal damage ... equal to the number of Goblins you control" (CR 603.5, 608.2h): decided and counted as
/// the ability resolves, this creature among the Goblins if it is still there. "Goblins" follows its text (CR 612.2).
fn may_blast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        let goblin = g.words(item.object).subtype(Subtype::Goblin);
        let goblins = permanents_with_subtype_you_control(g, item.controller, goblin) as u32;
        damage_target(g, item, 0, goblins);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_blast,
        "When this creature enters, you may have it deal damage to target creature or planeswalker equal to the number of Goblins you control.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER])],
    ..oracle::MUNITIONS_EXPERT
};
