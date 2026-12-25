use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Tap all lands you control" (CR 701.26a): every land the ability's controller controls, tapped together; an already
/// tapped land stays tapped.
fn tap_all_lands_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    g.tap_together(&lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, tap_all_lands_you_control, "When this creature enters, tap all lands you control.")],
    ..oracle::SILT_CRAWLER
};
