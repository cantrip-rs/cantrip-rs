use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all tapped creatures." (CR 701.8a, 608.2c): every creature tapped as the spell resolves, whoever controls it, destroyed at
/// once.
fn destroy_all_tapped_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.obj(id).tapped).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_tapped_creatures), ..oracle::GUAN_YUS_1_000_LI_MARCH };
