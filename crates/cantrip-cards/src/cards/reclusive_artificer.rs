use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, damage_target, effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("DealDamage", "have this creature deal damage to the target creature equal to the number of artifacts you control?", "", "Deal damage", "Don't").no_default();

/// "When this creature enters, you may have it deal damage to target creature equal to the number of artifacts you control." (CR 603.5,
/// 608.2h): the controller decides as the ability resolves, and the number of artifacts is counted then. With no artifact it deals 0.
fn have_it_deal_damage_equal_to_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        let x = artifacts_you_control(g, item.controller) as u32;
        damage_target(g, item, 0, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        have_it_deal_damage_equal_to_artifacts,
        "When this creature enters, you may have it deal damage to target creature equal to the number of artifacts you control.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::RECLUSIVE_ARTIFICER
};
