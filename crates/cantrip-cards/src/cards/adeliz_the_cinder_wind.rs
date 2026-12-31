use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::INSTANT_OR_SORCERY_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, Wizards you control get +1/+1 until end of turn." (CR 603.2, 611.2c): the
/// Wizards are those you control as the ability resolves, Adeliz among them; a creature that becomes a Wizard later that turn is
/// not pumped (ruling 2018-04-27). The pump resolves before the spell, so a countered spell still pumps them.
fn wizards_get_plus_one_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::subtype_you_control_get(g, item, Subtype::Wizard, 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        wizards_get_plus_one_plus_one,
        "Whenever you cast an instant or sorcery spell, Wizards you control get +1/+1 until end of turn.",
    )],
    ..oracle::ADELIZ_THE_CINDER_WIND
};
