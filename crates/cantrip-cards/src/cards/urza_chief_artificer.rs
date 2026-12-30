use cantrip_api::*;
use cantrip_mechanics::tokens::{self, CONSTRUCT};
use cantrip_mechanics::{affinity, statics, triggers};
use cantrip_oracle as oracle;

/// "Create a 0/0 colorless Construct artifact creature token with 'This token gets +1/+1 for each artifact you control.'"
fn make_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CONSTRUCT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifact_creatures],
    statics: &[static_ability(Layer::Ability, statics::your_artifact_creatures, statics::have_menace, "Artifact creatures you control have menace.")],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        make_construct,
        "At the beginning of your end step, create a 0/0 colorless Construct artifact creature token with \"This token gets +1/+1 for each artifact you control.\"",
    )],
    ..oracle::URZA_CHIEF_ARTIFICER
};

pub static EXTRA: &[&CardDef] = &[&CONSTRUCT];
