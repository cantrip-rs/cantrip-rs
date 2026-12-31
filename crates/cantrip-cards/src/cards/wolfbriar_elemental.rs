use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "When this creature enters, create a 2/2 green Wolf creature token for each time it was kicked" (CR 111.1, 702.33d): the
/// kicks are counted on the creature as it entered, and each one makes one Wolf under its controller. Zero kicks make none.
fn create_a_wolf_per_kick(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let kicks = g.obj(item.object).kicked;
    tokens::create(g, item.controller, &tokens::WOLF, kicks)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{G}")),
    abilities: &[triggered(
        THIS_ENTERS,
        create_a_wolf_per_kick,
        "When this creature enters, create a 2/2 green Wolf creature token for each time it was kicked.",
    )],
    ..oracle::WOLFBRIAR_ELEMENTAL
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
