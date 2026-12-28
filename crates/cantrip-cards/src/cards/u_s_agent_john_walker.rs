use cantrip_api::*;
use cantrip_mechanics::attach::create_equipment_attached_to_this;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a ... Sturdy Shield ... Attach it to U.S.Agent."
fn create_and_attach_shield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    create_equipment_attached_to_this(g, item, &tokens::STURDY_SHIELD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_and_attach_shield,
        "When U.S.Agent enters, create a colorless Equipment artifact token named Sturdy Shield with \"Equipped creature gets +1/+2\" and equip {2}. Attach it to U.S.Agent.",
    )],
    ..oracle::U_S_AGENT_JOHN_WALKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::STURDY_SHIELD];
