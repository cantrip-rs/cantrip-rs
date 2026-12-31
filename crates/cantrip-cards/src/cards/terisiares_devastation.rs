use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, tokens};
use cantrip_mechanics::effects::pump_all_creatures;
use cantrip_oracle as oracle;

/// "You lose X life and create X tapped Powerstone tokens. Then all creatures get -1/-1 until end of turn for each artifact
/// you control." X is the value announced as the spell was cast (CR 601.2b): the life is lost and the tokens are created as the
/// spell resolves (CR 119.3, CR 111.10h). The number of artifacts is counted after those Powerstones are on the battlefield
/// (CR 608.2c), so the Powerstones count, and the -1/-1 change goes to every creature there at resolution (CR 611.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, item.x as i32);
    tokens::create_by_rule(g, item.controller, &tokens::POWERSTONE, item.x, true)?;
    g.end_sentence();
    let artifacts = artifacts_you_control(g, item.controller) as i32;
    pump_all_creatures(g, item.object, -artifacts, -artifacts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::TERISIARES_DEVASTATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
